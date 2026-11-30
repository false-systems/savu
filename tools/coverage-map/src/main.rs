//! EXPLAIN-only recorder. No workload execution or memory instrumentation.
#![forbid(unsafe_code)]
mod schemas;

use async_trait::async_trait;
use datafusion::{
    arrow::datatypes::{Schema, SchemaRef},
    catalog::{Session, TableProvider},
    common::{
        Constraints, Result, Statistics, config::ConfigOptions, exec_err,
        tree_node::TreeNodeRecursion,
    },
    datasource::ViewTable,
    execution::{
        TaskContext,
        context::{SessionConfig, SessionContext},
        session_state::SessionStateBuilder,
    },
    logical_expr::{Expr, LogicalPlan, TableType, logical_plan::DdlStatement},
    physical_expr::{EquivalenceProperties, PhysicalExpr},
    physical_optimizer::optimizer::{PhysicalOptimizer, PhysicalOptimizerRule},
    physical_plan::{
        DisplayAs, DisplayFormatType, ExecutionPlan, Partitioning, PlanProperties,
        SendableRecordBatchStream,
        aggregates::AggregateExec,
        displayable,
        execution_plan::{Boundedness, EmissionType},
        explain::ExplainExec,
        joins::HashJoinExec,
        sorts::{sort::SortExec, sort_preserving_merge::SortPreservingMergeExec},
        statistics::StatisticsArgs,
    },
};
use serde_json::{Value, json};
use std::{
    fmt, fs,
    path::Path,
    sync::{Arc, Mutex},
};

const SOURCE: &str = "500744d5c25499055e3b2ca46b022bc425989203";
const TABLES: &[&str] = &[
    "part", "supplier", "partsupp", "customer", "orders", "lineitem", "nation", "region",
];

fn statements(sql: &str) -> Result<Vec<String>> {
    Ok(datafusion::sql::parser::DFParser::parse_sql(sql)?
        .into_iter()
        .map(|s| s.to_string())
        .collect())
}

#[derive(Debug)]
struct SchemaOnlyTable {
    name: String,
    schema: SchemaRef,
    constraints: Constraints,
}
#[async_trait]
impl TableProvider for SchemaOnlyTable {
    fn schema(&self) -> SchemaRef {
        self.schema.clone()
    }
    fn table_type(&self) -> TableType {
        TableType::Base
    }
    fn constraints(&self) -> Option<&Constraints> {
        Some(&self.constraints)
    }
    async fn scan(
        &self,
        _: &dyn Session,
        projection: Option<&Vec<usize>>,
        _: &[Expr],
        _: Option<usize>,
    ) -> Result<Arc<dyn ExecutionPlan>> {
        let schema = match projection {
            Some(p) => Arc::new(self.schema.project(p)?),
            None => self.schema.clone(),
        };
        Ok(Arc::new(SchemaOnlyScan::new(self.name.clone(), schema)))
    }
}

#[derive(Debug)]
struct SchemaOnlyScan {
    table: String,
    properties: Arc<PlanProperties>,
}
impl SchemaOnlyScan {
    fn new(table: String, schema: SchemaRef) -> Self {
        Self {
            table,
            properties: Arc::new(PlanProperties::new(
                EquivalenceProperties::new(schema),
                Partitioning::UnknownPartitioning(1),
                EmissionType::Incremental,
                Boundedness::Bounded,
            )),
        }
    }
}
impl DisplayAs for SchemaOnlyScan {
    fn fmt_as(&self, _: DisplayFormatType, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "SchemaOnlyScan: table={}, statistics=unknown, execution=disabled",
            self.table
        )
    }
}
impl ExecutionPlan for SchemaOnlyScan {
    fn name(&self) -> &str {
        "SchemaOnlyScan"
    }
    fn properties(&self) -> &Arc<PlanProperties> {
        &self.properties
    }
    fn children(&self) -> Vec<&Arc<dyn ExecutionPlan>> {
        vec![]
    }
    fn apply_expressions(
        &self,
        _: &mut dyn FnMut(&Arc<dyn PhysicalExpr>) -> Result<TreeNodeRecursion>,
    ) -> Result<TreeNodeRecursion> {
        Ok(TreeNodeRecursion::Continue)
    }
    fn with_new_children(
        self: Arc<Self>,
        children: Vec<Arc<dyn ExecutionPlan>>,
    ) -> Result<Arc<dyn ExecutionPlan>> {
        if !children.is_empty() {
            return exec_err!("schema-only leaf cannot have children");
        }
        Ok(self)
    }
    fn execute(&self, _: usize, _: Arc<TaskContext>) -> Result<SendableRecordBatchStream> {
        exec_err!("WORKLOAD EXECUTION FORBIDDEN: schema-only coverage recorder")
    }
    fn statistics_from_inputs(
        &self,
        _: &[Arc<Statistics>],
        _: &StatisticsArgs,
    ) -> Result<Arc<Statistics>> {
        Ok(Arc::new(Statistics::new_unknown(&self.schema())))
    }
}

#[derive(Debug, Default)]
struct Observe(Mutex<Option<Arc<dyn ExecutionPlan>>>);
impl PhysicalOptimizerRule for Observe {
    fn optimize(
        &self,
        plan: Arc<dyn ExecutionPlan>,
        _: &ConfigOptions,
    ) -> Result<Arc<dyn ExecutionPlan>> {
        *self.0.lock().expect("observer mutex") = Some(plan.clone());
        Ok(plan)
    }
    fn name(&self) -> &str {
        "coverage_observe_only"
    }
    fn schema_check(&self) -> bool {
        true
    }
}

fn fields(s: &Schema) -> Vec<Value> {
    s.fields().iter().map(|f| json!({"name":f.name(),"type":format!("{:?}",f.data_type()),"nullable":f.is_nullable()})).collect()
}

fn inventory(plan: &Arc<dyn ExecutionPlan>, path: String, nodes: &mut Vec<Value>) -> Result<()> {
    let mut node = json!({"path":path,"operator":plan.name(),
        "display":displayable(plan.as_ref()).one_line().to_string(),
        "partitions":plan.properties().partitioning.partition_count(),
        "partitioning":format!("{:?}",plan.properties().partitioning),
        "output_fields":fields(&plan.schema()),
        "input_fields":plan.children().iter().map(|p| fields(&p.schema())).collect::<Vec<_>>()});
    if let Some(agg) = plan.downcast_ref::<AggregateExec>() {
        let input = agg.input().schema();
        let original = agg.input_schema();
        let keys = agg.group_expr().expr().iter().map(|(e,alias)| Ok(json!({
            "expression":e.to_string(),"alias":alias,"type":format!("{:?}",e.data_type(&input)?),"nullable":e.nullable(&input)?
        }))).collect::<Result<Vec<_>>>()?;
        let functions = agg.aggr_expr().iter().map(|a| {
            let args = a.expressions().iter().map(|e| Ok(json!({"expression":e.to_string(),
                "type":format!("{:?}",e.data_type(&original)?),"nullable":e.nullable(&original)?})))
                .collect::<Result<Vec<_>>>()?;
            Ok(json!({"function":a.fun().name(),"name":a.name(),"distinct":a.is_distinct(),"arguments":args}))
        }).collect::<Result<Vec<_>>>()?;
        node["aggregate"] = json!({"mode":format!("{:?}",agg.mode()),"keys":keys,"functions":functions,
            "filters":agg.filter_expr().iter().map(|f|f.as_ref().map(ToString::to_string)).collect::<Vec<_>>()});
    }
    if let Some(join) = plan.downcast_ref::<HashJoinExec>() {
        let keys = join.on().iter().map(|(l,r)| Ok(json!({
            "left":l.to_string(),"left_type":format!("{:?}",l.data_type(&join.left().schema())?),
            "right":r.to_string(),"right_type":format!("{:?}",r.data_type(&join.right().schema())?)
        }))).collect::<Result<Vec<_>>>()?;
        node["join"] = json!({"mode":format!("{:?}",join.partition_mode()),"keys":keys});
    }
    let sort = plan
        .downcast_ref::<SortExec>()
        .map(|s| (s.expr(), s.fetch()))
        .or_else(|| {
            plan.downcast_ref::<SortPreservingMergeExec>()
                .map(|s| (s.expr(), s.fetch()))
        });
    if let Some((order, fetch)) = sort {
        let keys = order.iter().map(|s| Ok(json!({"expression":s.to_string(),
            "type":format!("{:?}",s.expr.data_type(&plan.schema())?),"nullable":s.expr.nullable(&plan.schema())?})))
            .collect::<Result<Vec<_>>>()?;
        node["sort"] = json!({"keys":keys,"fetch":fetch});
    }
    nodes.push(node);
    for (i, child) in plan.children().iter().enumerate() {
        inventory(child, format!("{path}.{i}"), nodes)?;
    }
    Ok(())
}

fn session(target: Option<usize>, workload: &str) -> (SessionContext, Arc<Observe>) {
    let mut config = SessionConfig::new();
    if workload == "clickbench" {
        // The benchmark runner sets this for both single and partitioned files.
        config.options_mut().execution.parquet.binary_as_string = true;
    }
    if let Some(n) = target {
        config = config.with_target_partitions(n);
    }
    let observer = Arc::new(Observe::default());
    let mut rules = PhysicalOptimizer::new().rules;
    rules.push(observer.clone());
    let state = SessionStateBuilder::new()
        .with_default_features()
        .with_config(config)
        .with_physical_optimizer_rules(rules)
        .build();
    (SessionContext::new_with_state(state), observer)
}

async fn add_tables(ctx: &SessionContext, workload: &str, hits: SchemaRef) -> Result<()> {
    if workload == "clickbench" {
        ctx.register_table(
            "hits_raw",
            Arc::new(SchemaOnlyTable {
                name: "hits_raw".into(),
                schema: hits,
                constraints: Constraints::new_unverified(vec![]),
            }),
        )?;
        let logical = ctx.state().create_logical_plan("SELECT * EXCEPT (\"EventDate\"), CAST(CAST(\"EventDate\" AS INTEGER) AS DATE) AS \"EventDate\" FROM hits_raw").await?;
        ctx.register_table("hits", Arc::new(ViewTable::new(logical, None)))?;
    } else {
        for &name in TABLES {
            let schema = Arc::new(schemas::get_tpch_table_schema(name));
            let constraints = schemas::table_constraints(name, &schema);
            ctx.register_table(
                name,
                Arc::new(SchemaOnlyTable {
                    name: name.into(),
                    schema,
                    constraints,
                }),
            )?;
        }
    }
    Ok(())
}

async fn explain(ctx: &SessionContext, observer: &Observe, sql: &str) -> Result<Value> {
    let logical = ctx.state().create_logical_plan(sql).await?;
    match logical {
        LogicalPlan::Ddl(DdlStatement::CreateView(v)) => {
            ctx.register_table(
                v.name.clone(),
                Arc::new(ViewTable::new((*v.input).clone(), v.definition.clone())),
            )?;
            return Ok(json!({"setup":"register logical view only; no execution","sql":sql}));
        }
        LogicalPlan::Ddl(DdlStatement::DropView(v)) => {
            ctx.deregister_table(v.name)?;
            return Ok(json!({"setup":"remove logical view only; no execution","sql":sql}));
        }
        LogicalPlan::Ddl(_) | LogicalPlan::Dml(_) | LogicalPlan::Statement(_) => {
            return exec_err!("unsupported setup statement; stop");
        }
        _ => {}
    }
    *observer.0.lock().expect("observer mutex") = None;
    let frame = ctx.sql(&format!("EXPLAIN VERBOSE {sql}")).await?;
    let physical = frame.create_physical_plan().await?;
    let explanation = physical.downcast_ref::<ExplainExec>().ok_or_else(|| {
        datafusion::common::DataFusionError::Execution("expected ExplainExec".into())
    })?;
    let final_text = explanation
        .stringified_plans()
        .iter()
        .find(|p| p.plan_type.to_string() == "physical_plan")
        .ok_or_else(|| {
            datafusion::common::DataFusionError::Execution(
                "EXPLAIN lacks a final physical plan".into(),
            )
        })?;
    let plan = observer
        .0
        .lock()
        .expect("observer mutex")
        .take()
        .ok_or_else(|| {
            datafusion::common::DataFusionError::Execution("EXPLAIN observer not reached".into())
        })?;
    let captured = displayable(plan.as_ref()).indent(false).to_string();
    if captured.trim() != final_text.plan.trim() {
        return exec_err!("observer differs from final EXPLAIN plan; stop");
    }
    let mut nodes = Vec::new();
    inventory(&plan, "0".into(), &mut nodes)?;
    Ok(json!({"sql":sql,"physical_plan":final_text.plan.to_string(),"operators":nodes}))
}

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 4 && !(args.len() == 5 && args[4] == "--resume-existing") {
        return Err("usage: savu-coverage-map UPSTREAM_CHECKOUT PARQUET_FOOTER OUTPUT_DIR".into());
    }
    let upstream = Path::new(&args[1]);
    let out = Path::new(&args[3]);
    fs::create_dir_all(out)?;
    let metadata = datafusion::parquet::file::metadata::ParquetMetaDataReader::decode_metadata(
        &fs::read(&args[2])?,
    )?;
    let raw_hits = datafusion::parquet::arrow::parquet_to_arrow_schema(
        metadata.file_metadata().schema_descr(),
        metadata.file_metadata().key_value_metadata(),
    )?;
    // Match the pinned ParquetFormat::infer_schema default, not a Utf8 override.
    let strings = datafusion_datasource_parquet::transform_binary_to_string(&raw_hits);
    let hits = Arc::new(datafusion_datasource_parquet::transform_schema_to_view(
        &strings,
    ));
    let schemas = json!({"hits_raw":fields(&hits),"derived_from_tpch":TABLES.iter().map(|t|(*t,fields(&schemas::get_tpch_table_schema(t)))).collect::<std::collections::BTreeMap<_,_>>()});
    fs::write(
        out.join("schemas.json"),
        serde_json::to_string_pretty(&schemas)?,
    )?;
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    for (workload, first, end, dir) in [
        ("clickbench", 0, 42, "benchmarks/queries/clickbench/queries"),
        ("derived-from-tpch", 1, 22, "benchmarks/queries"),
    ] {
        for q in first..=end {
            let filename = format!("{dir}/q{q}.sql");
            let sql = fs::read_to_string(upstream.join(&filename))?;
            let destination = out.join(format!("{workload}-q{q:02}.json"));
            if destination.exists() {
                if args.get(4).map(String::as_str) == Some("--resume-existing") {
                    let saved: Value = serde_json::from_slice(&fs::read(&destination)?)?;
                    if saved["source_commit"] != SOURCE
                        || saved["source_sql"] != sql
                        || saved["plans"].as_array().map(Vec::len) != Some(2)
                    {
                        return Err(format!(
                            "existing artifact does not match source: {}",
                            destination.display()
                        )
                        .into());
                    }
                    println!("preserved {workload} q{q}: existing plans unchanged");
                    continue;
                }
                return Err(format!("refusing to overwrite {}", destination.display()).into());
            }
            let mut records = Vec::new();
            for (label, target) in [("one", Some(1)), ("default", None)] {
                let (ctx, observer) = session(target, workload);
                rt.block_on(add_tables(&ctx, workload, hits.clone()))?;
                let config = ctx.copied_config();
                let options = config
                    .options()
                    .entries()
                    .into_iter()
                    .map(|e| json!({"key":e.key,"value":e.value}))
                    .collect::<Vec<_>>();
                let mut plans = Vec::new();
                for statement in statements(&sql)? {
                    plans.push(rt.block_on(explain(&ctx, &observer, &statement))?);
                }
                records.push(json!({"setting":label,"target_partitions":config.target_partitions(),"effective_options":options,"statements":plans}));
            }
            let record = json!({"workload":workload,"query":q,"source_commit":SOURCE,"source_file":filename,"source_sql":sql,
                "datafusion":"55.2.0","statistics":"unknown; schema-only non-executable source","scan_partitions":1,"plans":records});
            fs::write(&destination, serde_json::to_string_pretty(&record)?)?;
            println!("recorded {workload} q{q}: two EXPLAIN plans, no execution");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sql_comments_and_literals_do_not_split_statements() {
        let parsed =
            statements("-- counts characters; use bytes instead\nSELECT 1; SELECT ';'").unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0], "SELECT 1");
        assert_eq!(parsed[1], "SELECT ';'");
    }
    #[test]
    fn scan_execution_is_forbidden() {
        let scan = SchemaOnlyScan::new("fixture".into(), Arc::new(Schema::empty()));
        let error = scan
            .execute(0, Arc::new(TaskContext::default()))
            .err()
            .expect("must refuse execution");
        assert!(error.to_string().contains("WORKLOAD EXECUTION FORBIDDEN"));
    }
    #[test]
    fn unknown_statistics_are_not_empty_statistics() {
        let scan = SchemaOnlyScan::new("fixture".into(), Arc::new(Schema::empty()));
        let stats = scan
            .statistics_from_inputs(&[], &StatisticsArgs::new())
            .unwrap();
        assert_eq!(format!("{:?}", stats.num_rows), "Absent");
    }
}
