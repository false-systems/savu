# Candidate details

Generated from saved plans under the frozen rules. Counts are query/setting units. Shape payloads include types and value-width bounds, not measured allocations. A bound of 0 denotes fixed-width, null means unknown. Original expressions remain in each plan.

## S553

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 1.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q19/one |  |  |
| clickbench-q42/one | S086, S679 |  |
| derived-from-tpch-q02/one | S098, S207, S208, S221, S243, S257, S259, S261, S267, S549, S653 | n_name:Utf8; p_mfgr:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |
| derived-from-tpch-q03/one | S128, S195, S272, S534, S538, S662 |  |
| derived-from-tpch-q04/one | S080, S268, S549, S647 | key bytes for o_orderpriority@0; o_orderpriority:Utf8 |
| derived-from-tpch-q05/one | S144, S187, S191, S217, S233, S542, S651 | key bytes for n_name@2; n_name:Utf8 |
| derived-from-tpch-q08/one | S124, S179, S183, S185, S203, S218, S272, S539, S640 | n_name:Utf8 |
| derived-from-tpch-q09/one | S138, S181, S199, S229, S231, S272, S646 | key bytes for nation@0; nation:Utf8 |
| derived-from-tpch-q11/one | S112, S115, S193, S211, S213, S223, S282, S551, S643 |  |
| derived-from-tpch-q16/one | S010, S162, S233, S247, S548, S648 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8 |
| derived-from-tpch-q17/one | S095, S101, S188, S205 |  |
| derived-from-tpch-q18/one | S107, S108, S239, S241, S267, S672 | c_name:Utf8; key bytes for c_name@1 |
| derived-from-tpch-q20/one | S104, S225, S226, S255, S265, S541, S650 | s_address:Utf8; s_name:Utf8 |
| derived-from-tpch-q21/one | S080, S245, S275, S277, S278, S542, S673 | key bytes for s_name@0; s_name:Utf8 |

## S050

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 1.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q00/one |  |  |
| clickbench-q01/one | S523 |  |
| clickbench-q20/one | S523 |  |

## S029

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 1.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q02/one |  |  |

## S089

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Date32"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "max"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Date32"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "min"
      }
    ],
    "keys": [],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 1.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q06/one |  |  |

## S147

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      }
    ],
    "keys": [],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 1.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q03/one |  |  |

## S150

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 1.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q29/one |  |  |

## S325

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q19/default | S627 |  |
| clickbench-q42/default | S084, S085, S366, S479, S520, S620 |  |
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |
| derived-from-tpch-q03/default | S129, S196, S274, S306, S310, S361, S369, S398, S402, S462, S501, S605, S614, S625 | c_mktsegment:Utf8 |
| derived-from-tpch-q04/default | S078, S079, S270, S321, S373, S404, S409, S447, S508, S603, S604 | key bytes for o_orderpriority@0; o_orderpriority:Utf8 |
| derived-from-tpch-q05/default | S142, S143, S189, S192, S219, S234, S314, S384, S390, S395, S399, S406, S424, S430, S451, S512, S559, S564, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |
| derived-from-tpch-q09/default | S136, S137, S182, S200, S230, S232, S274, S367, S388, S389, S397, S416, S433, S446, S505, S567, S571, S574, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |
| derived-from-tpch-q11/default | S110, S111, S113, S114, S194, S212, S214, S224, S282, S288, S323, S392, S419, S431, S434, S443, S500, S581, S584, S587, S625 | n_name:Utf8 |
| derived-from-tpch-q16/default | S011, S160, S161, S234, S248, S320, S411, S414, S421, S437, S448, S509, S580, S623, S625 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8; s_comment:Utf8 |
| derived-from-tpch-q17/default | S093, S094, S099, S100, S190, S206, S287, S380, S416, S566, S608, S624 | p_brand:Utf8; p_container:Utf8 |
| derived-from-tpch-q18/default | S105, S106, S109, S240, S242, S269, S372, S407, S472, S506, S561, S563, S573, S608 | c_name:Utf8; key bytes for c_name@1 |
| derived-from-tpch-q20/default | S102, S103, S227, S228, S256, S266, S313, S377, S392, S416, S417, S422, S436, S450, S511, S579, S585, S616, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |
| derived-from-tpch-q21/default | S078, S079, S246, S276, S279, S280, S314, S370, S375, S376, S387, S392, S405, S426, S428, S473, S507, S565, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S625

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |
| derived-from-tpch-q03/default | S129, S196, S274, S306, S310, S325, S361, S369, S398, S402, S462, S501, S605, S614 | c_mktsegment:Utf8 |
| derived-from-tpch-q05/default | S142, S143, S189, S192, S219, S234, S314, S325, S384, S390, S395, S399, S406, S424, S430, S451, S512, S559, S564, S570, S586, S615 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |
| derived-from-tpch-q07/default | S139, S140, S178, S198, S216, S234, S312, S317, S362, S374, S385, S391, S401, S427, S438, S445, S504, S559, S575, S587, S617 | n_name:Utf8 |
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |
| derived-from-tpch-q09/default | S136, S137, S182, S200, S230, S232, S274, S325, S367, S388, S389, S397, S416, S433, S446, S505, S567, S571, S574, S582, S587 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |
| derived-from-tpch-q11/default | S110, S111, S113, S114, S194, S212, S214, S224, S282, S288, S323, S325, S392, S419, S431, S434, S443, S500, S581, S584, S587 | n_name:Utf8 |
| derived-from-tpch-q16/default | S011, S160, S161, S234, S248, S320, S325, S411, S414, S421, S437, S448, S509, S580, S623 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8; s_comment:Utf8 |
| derived-from-tpch-q20/default | S102, S103, S227, S228, S256, S266, S313, S325, S377, S392, S416, S417, S422, S436, S450, S511, S579, S585, S616 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |
| derived-from-tpch-q21/default | S078, S079, S246, S276, S279, S280, S314, S325, S370, S375, S376, S387, S392, S405, S426, S428, S473, S507, S565, S588, S613 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S638

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q05/default | S015, S016, S169, S170, S285, S357 | SearchPhrase:Utf8View; alias1:Utf8View; key bytes for SearchPhrase@0; key bytes for alias1@0 |
| clickbench-q12/default | S081, S082, S329, S344, S474, S515 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0 |
| clickbench-q20/default | S048, S049, S285, S295 | URL:Utf8View |
| clickbench-q25/default | S329, S478, S519 | SearchPhrase:Utf8View |
| clickbench-q28/default | S039, S040, S329, S330, S425, S480, S522 | Referer:Utf8View; k:Utf8View; key bytes for regexp_replace(Referer@0, ^https?://(?:www\.)?([^/]+)/.*$, \1); key bytes for regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1"))@0; min(hits.Referer):Utf8View; min(hits.Referer)[value]:Utf8View; regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1")):Utf8View; retained extremum bytes in min(hits.Referer) |
| clickbench-q33/default | S081, S082, S350, S474, S515 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q34/default | S081, S082, S350, S468, S499 | URL:Utf8View; key bytes for URL@0 |

## S081

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q12/default | S082, S329, S344, S474, S515, S638 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0 |
| clickbench-q33/default | S082, S350, S474, S515, S638 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q34/default | S082, S350, S468, S499, S638 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q36/default | S082, S329, S350, S474, S515, S631 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q37/default | S082, S329, S347, S474, S515, S636 | Title:Utf8View; key bytes for Title@0 |
| clickbench-q38/default | S082, S329, S350, S475, S516, S630 | URL:Utf8View; key bytes for URL@0 |

## S082

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q12/default | S081, S329, S344, S474, S515, S638 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0 |
| clickbench-q33/default | S081, S350, S474, S515, S638 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q34/default | S081, S350, S468, S499, S638 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q36/default | S081, S329, S350, S474, S515, S631 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q37/default | S081, S329, S347, S474, S515, S636 | Title:Utf8View; key bytes for Title@0 |
| clickbench-q38/default | S081, S329, S350, S475, S516, S630 | URL:Utf8View; key bytes for URL@0 |

## S083

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q12/one | S557, S674 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0 |
| clickbench-q33/one | S674 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q34/one | S668 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q36/one | S557, S674 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q37/one | S557, S674 | Title:Utf8View; key bytes for Title@0 |
| clickbench-q38/one | S557, S675 | URL:Utf8View; key bytes for URL@0 |

## S329

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q12/default | S081, S082, S344, S474, S515, S638 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0 |
| clickbench-q25/default | S478, S519, S638 | SearchPhrase:Utf8View |
| clickbench-q28/default | S039, S040, S330, S425, S480, S522, S638 | Referer:Utf8View; k:Utf8View; key bytes for regexp_replace(Referer@0, ^https?://(?:www\.)?([^/]+)/.*$, \1); key bytes for regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1"))@0; min(hits.Referer):Utf8View; min(hits.Referer)[value]:Utf8View; regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1")):Utf8View; retained extremum bytes in min(hits.Referer) |
| clickbench-q36/default | S081, S082, S350, S474, S515, S631 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q37/default | S081, S082, S347, S474, S515, S636 | Title:Utf8View; key bytes for Title@0 |
| clickbench-q38/default | S081, S082, S350, S475, S516, S630 | URL:Utf8View; key bytes for URL@0 |

## S474

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q10/default | S012, S013, S163, S164, S322, S334, S335, S515, S626 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@0; key bytes for MobilePhoneModel@1 |
| clickbench-q12/default | S081, S082, S329, S344, S515, S638 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0 |
| clickbench-q13/default | S012, S013, S163, S164, S322, S343, S344, S515, S626 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1 |
| clickbench-q33/default | S081, S082, S350, S515, S638 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q36/default | S081, S082, S329, S350, S515, S631 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q37/default | S081, S082, S329, S347, S515, S636 | Title:Utf8View; key bytes for Title@0 |

## S515

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q10/default | S012, S013, S163, S164, S322, S334, S335, S474, S626 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@0; key bytes for MobilePhoneModel@1 |
| clickbench-q12/default | S081, S082, S329, S344, S474, S638 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0 |
| clickbench-q13/default | S012, S013, S163, S164, S322, S343, S344, S474, S626 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1 |
| clickbench-q33/default | S081, S082, S350, S474, S638 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q36/default | S081, S082, S329, S350, S474, S631 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q37/default | S081, S082, S329, S347, S474, S636 | Title:Utf8View; key bytes for Title@0 |

## S557

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q12/one | S083, S674 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0 |
| clickbench-q25/one | S678 | SearchPhrase:Utf8View |
| clickbench-q28/one | S041, S558, S680 | Referer:Utf8View; key bytes for regexp_replace(Referer@0, ^https?://(?:www\.)?([^/]+)/.*$, \1); min(hits.Referer):Utf8View; regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1")):Utf8View; retained extremum bytes in min(hits.Referer) |
| clickbench-q36/one | S083, S674 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q37/one | S083, S674 | Title:Utf8View; key bytes for Title@0 |
| clickbench-q38/one | S083, S675 | URL:Utf8View; key bytes for URL@0 |

## S626

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q10/default | S012, S013, S163, S164, S322, S334, S335, S474, S515 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@0; key bytes for MobilePhoneModel@1 |
| clickbench-q13/default | S012, S013, S163, S164, S322, S343, S344, S474, S515 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1 |
| clickbench-q16/default | S069, S070, S351, S468, S499 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |
| clickbench-q17/default | S069, S070, S284, S351 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |
| clickbench-q24/default | S322, S470, S514 | SearchPhrase:Utf8View |
| clickbench-q26/default | S322, S469, S513 | SearchPhrase:Utf8View |

## S674

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q10/one | S014, S165, S550 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@0; key bytes for MobilePhoneModel@1 |
| clickbench-q12/one | S083, S557 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0 |
| clickbench-q13/one | S014, S165, S550 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1 |
| clickbench-q33/one | S083 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q36/one | S083, S557 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q37/one | S083, S557 | Title:Utf8View; key bytes for Title@0 |

## S285

```json
{
  "input_partitions": [
    12
  ],
  "operator": "CoalescePartitionsExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q00/default | S048, S049, S591 |  |
| clickbench-q01/default | S048, S049, S295, S596 |  |
| clickbench-q04/default | S007, S008, S151, S152, S356, S627 |  |
| clickbench-q05/default | S015, S016, S169, S170, S357, S638 | SearchPhrase:Utf8View; alias1:Utf8View; key bytes for SearchPhrase@0; key bytes for alias1@0 |
| clickbench-q20/default | S048, S049, S295, S638 | URL:Utf8View |

## S587

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"s_suppkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |
| derived-from-tpch-q07/default | S139, S140, S178, S198, S216, S234, S312, S317, S362, S374, S385, S391, S401, S427, S438, S445, S504, S559, S575, S617, S625 | n_name:Utf8 |
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |
| derived-from-tpch-q09/default | S136, S137, S182, S200, S230, S232, S274, S325, S367, S388, S389, S397, S416, S433, S446, S505, S567, S571, S574, S582, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |
| derived-from-tpch-q11/default | S110, S111, S113, S114, S194, S212, S214, S224, S282, S288, S323, S325, S392, S419, S431, S434, S443, S500, S581, S584, S625 | n_name:Utf8 |

## S306

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/default | S129, S196, S274, S310, S325, S361, S369, S398, S402, S462, S501, S605, S614, S625 | c_mktsegment:Utf8 |
| derived-from-tpch-q10/default | S130, S131, S250, S252, S254, S314, S359, S363, S369, S399, S408, S467, S498, S560, S571, S607, S615 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_address@5; key bytes for c_comment@5; key bytes for c_comment@6; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for n_name@8; l_returnflag:Utf8; n_name:Utf8 |
| derived-from-tpch-q14/default | S119, S120, S206, S289, S379, S577, S605 | p_type:Utf8 |
| derived-from-tpch-q15/default | S133, S134, S172, S173, S264, S283, S290, S324, S383, S442, S497, S590, S605 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S314

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S142, S143, S189, S192, S219, S234, S325, S384, S390, S395, S399, S406, S424, S430, S451, S512, S559, S564, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |
| derived-from-tpch-q10/default | S130, S131, S250, S252, S254, S306, S359, S363, S369, S399, S408, S467, S498, S560, S571, S607, S615 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_address@5; key bytes for c_comment@5; key bytes for c_comment@6; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for n_name@8; l_returnflag:Utf8; n_name:Utf8 |
| derived-from-tpch-q13/default | S075, S076, S176, S273, S358, S399, S441, S496, S562, S618 | o_comment:Utf8 |
| derived-from-tpch-q21/default | S078, S079, S246, S276, S279, S280, S325, S370, S375, S376, S387, S392, S405, S426, S428, S473, S507, S565, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S322

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q10/default | S012, S013, S163, S164, S334, S335, S474, S515, S626 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@0; key bytes for MobilePhoneModel@1 |
| clickbench-q13/default | S012, S013, S163, S164, S343, S344, S474, S515, S626 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1 |
| clickbench-q24/default | S470, S514, S626 | SearchPhrase:Utf8View |
| clickbench-q26/default | S469, S513, S626 | SearchPhrase:Utf8View |

## S350

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"URL\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q33/default | S081, S082, S474, S515, S638 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q34/default | S081, S082, S468, S499, S638 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q36/default | S081, S082, S329, S474, S515, S631 | URL:Utf8View; key bytes for URL@0 |
| clickbench-q38/default | S081, S082, S329, S475, S516, S630 | URL:Utf8View; key bytes for URL@0 |

## S416

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"p_partkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |
| derived-from-tpch-q09/default | S136, S137, S182, S200, S230, S232, S274, S325, S367, S388, S389, S397, S433, S446, S505, S567, S571, S574, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |
| derived-from-tpch-q17/default | S093, S094, S099, S100, S190, S206, S287, S325, S380, S566, S608, S624 | p_brand:Utf8; p_container:Utf8 |
| derived-from-tpch-q20/default | S102, S103, S227, S228, S256, S266, S313, S325, S377, S392, S417, S422, S436, S450, S511, S579, S585, S616, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |

## S534

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/one | S128, S195, S272, S538, S553, S662 |  |
| derived-from-tpch-q10/one | S132, S249, S251, S253, S542, S667 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_comment@5; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@8; n_name:Utf8 |
| derived-from-tpch-q14/one | S121, S205 |  |
| derived-from-tpch-q15/one | S135, S174, S263, S283, S552, S642 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S542

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/one | S144, S187, S191, S217, S233, S553, S651 | key bytes for n_name@2; n_name:Utf8 |
| derived-from-tpch-q10/one | S132, S249, S251, S253, S534, S667 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_comment@5; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@8; n_name:Utf8 |
| derived-from-tpch-q13/one | S077, S175, S271, S641 |  |
| derived-from-tpch-q21/one | S080, S245, S275, S277, S278, S553, S673 | key bytes for s_name@0; s_name:Utf8 |

## S550

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q10/one | S014, S165, S674 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@0; key bytes for MobilePhoneModel@1 |
| clickbench-q13/one | S014, S165, S674 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1 |
| clickbench-q24/one | S670 | SearchPhrase:Utf8View |
| clickbench-q26/one | S669 | SearchPhrase:Utf8View |

## S627

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q03/default | S145, S146, S294 |  |
| clickbench-q04/default | S007, S008, S151, S152, S285, S356 |  |
| clickbench-q15/default | S075, S076, S353, S466, S495 |  |
| clickbench-q19/default | S325 |  |

## S048

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [],
    "mode": "Final"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q00/default | S049, S285, S591 |  |
| clickbench-q01/default | S049, S285, S295, S596 |  |
| clickbench-q20/default | S049, S285, S295, S638 | URL:Utf8View |

## S049

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q00/default | S048, S285, S591 |  |
| clickbench-q01/default | S048, S285, S295, S596 |  |
| clickbench-q20/default | S048, S285, S295, S638 | URL:Utf8View |

## S233

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/one | S144, S187, S191, S217, S542, S553, S651 | key bytes for n_name@2; n_name:Utf8 |
| derived-from-tpch-q07/one | S141, S177, S197, S215, S540, S545, S645 |  |
| derived-from-tpch-q16/one | S010, S162, S247, S548, S553, S648 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8 |

## S234

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S142, S143, S189, S192, S219, S314, S325, S384, S390, S395, S399, S406, S424, S430, S451, S512, S559, S564, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |
| derived-from-tpch-q07/default | S139, S140, S178, S198, S216, S312, S317, S362, S374, S385, S391, S401, S427, S438, S445, S504, S559, S575, S587, S617, S625 | n_name:Utf8 |
| derived-from-tpch-q16/default | S011, S160, S161, S248, S320, S325, S411, S414, S421, S437, S448, S509, S580, S623, S625 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8; s_comment:Utf8 |

## S272

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "RightSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/one | S128, S195, S534, S538, S553, S662 |  |
| derived-from-tpch-q08/one | S124, S179, S183, S185, S203, S218, S539, S553, S640 | n_name:Utf8 |
| derived-from-tpch-q09/one | S138, S181, S199, S229, S231, S553, S646 | key bytes for nation@0; nation:Utf8 |

## S274

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "RightSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/default | S129, S196, S306, S310, S325, S361, S369, S398, S402, S462, S501, S605, S614, S625 | c_mktsegment:Utf8 |
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |
| derived-from-tpch-q09/default | S136, S137, S182, S200, S230, S232, S325, S367, S388, S389, S397, S416, S433, S446, S505, S567, S571, S574, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |

## S290

```json
{
  "input_partitions": [
    12
  ],
  "operator": "CoalescePartitionsExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q06/default | S116, S117, S297, S592 |  |
| derived-from-tpch-q15/default | S133, S134, S172, S173, S264, S283, S306, S324, S383, S442, S497, S590, S605 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |
| derived-from-tpch-q19/default | S125, S126, S202, S305, S319, S378, S413, S606, S622 | l_shipinstruct:Utf8; l_shipmode:Utf8; p_brand:Utf8; p_container:Utf8 |

## S392

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"n_nationkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/default | S110, S111, S113, S114, S194, S212, S214, S224, S282, S288, S323, S325, S419, S431, S434, S443, S500, S581, S584, S587, S625 | n_name:Utf8 |
| derived-from-tpch-q20/default | S102, S103, S227, S228, S256, S266, S313, S325, S377, S416, S417, S422, S436, S450, S511, S579, S585, S616, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |
| derived-from-tpch-q21/default | S078, S079, S246, S276, S279, S280, S314, S325, S370, S375, S376, S387, S405, S426, S428, S473, S507, S565, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S399

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"o_custkey\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S142, S143, S189, S192, S219, S234, S314, S325, S384, S390, S395, S406, S424, S430, S451, S512, S559, S564, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |
| derived-from-tpch-q10/default | S130, S131, S250, S252, S254, S306, S314, S359, S363, S369, S408, S467, S498, S560, S571, S607, S615 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_address@5; key bytes for c_comment@5; key bytes for c_comment@6; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for n_name@8; l_returnflag:Utf8; n_name:Utf8 |
| derived-from-tpch-q13/default | S075, S076, S176, S273, S314, S358, S441, S496, S562, S618 | o_comment:Utf8 |

## S424

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"r_regionkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |
| derived-from-tpch-q05/default | S142, S143, S189, S192, S219, S234, S314, S325, S384, S390, S395, S399, S406, S430, S451, S512, S559, S564, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S559

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"c_custkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S142, S143, S189, S192, S219, S234, S314, S325, S384, S390, S395, S399, S406, S424, S430, S451, S512, S564, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |
| derived-from-tpch-q07/default | S139, S140, S178, S198, S216, S234, S312, S317, S362, S374, S385, S391, S401, S427, S438, S445, S504, S575, S587, S617, S625 | n_name:Utf8 |
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S571

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"n_nationkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |
| derived-from-tpch-q09/default | S136, S137, S182, S200, S230, S232, S274, S325, S367, S388, S389, S397, S416, S433, S446, S505, S567, S574, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |
| derived-from-tpch-q10/default | S130, S131, S250, S252, S254, S306, S314, S359, S363, S369, S399, S408, S467, S498, S560, S607, S615 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_address@5; key bytes for c_comment@5; key bytes for c_comment@6; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for n_name@8; l_returnflag:Utf8; n_name:Utf8 |

## S596

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q01/default | S048, S049, S285, S295 |  |
| clickbench-q07/default | S060, S061, S301, S331, S439, S485 |  |
| clickbench-q29/default | S148, S149, S292 |  |

## S605

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/default | S129, S196, S274, S306, S310, S325, S361, S369, S398, S402, S462, S501, S614, S625 | c_mktsegment:Utf8 |
| derived-from-tpch-q14/default | S119, S120, S206, S289, S306, S379, S577 | p_type:Utf8 |
| derived-from-tpch-q15/default | S133, S134, S172, S173, S264, S283, S290, S306, S324, S383, S442, S497, S590 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S615

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S142, S143, S189, S192, S219, S234, S314, S325, S384, S390, S395, S399, S406, S424, S430, S451, S512, S559, S564, S570, S586, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |
| derived-from-tpch-q10/default | S130, S131, S250, S252, S254, S306, S314, S359, S363, S369, S399, S408, S467, S498, S560, S571, S607 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_address@5; key bytes for c_comment@5; key bytes for c_comment@6; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for n_name@8; l_returnflag:Utf8; n_name:Utf8 |

## S012

```json
{
  "aggregate": {
    "aggregates": [],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8View"
      },
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q10/default | S013, S163, S164, S322, S334, S335, S474, S515, S626 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@0; key bytes for MobilePhoneModel@1 |
| clickbench-q13/default | S013, S163, S164, S322, S343, S344, S474, S515, S626 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1 |

## S013

```json
{
  "aggregate": {
    "aggregates": [],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8View"
      },
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q10/default | S012, S163, S164, S322, S334, S335, S474, S515, S626 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@0; key bytes for MobilePhoneModel@1 |
| clickbench-q13/default | S012, S163, S164, S322, S343, S344, S474, S515, S626 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1 |

## S014

```json
{
  "aggregate": {
    "aggregates": [],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8View"
      },
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    null,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q10/one | S165, S550, S674 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@0; key bytes for MobilePhoneModel@1 |
| clickbench-q13/one | S165, S550, S674 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1 |

## S033

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q31/default | S034, S309, S354, S465, S494, S611 | SearchPhrase:Utf8View |
| clickbench-q32/default | S034, S354, S465, S494, S612 |  |

## S034

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q31/default | S033, S309, S354, S465, S494, S611 | SearchPhrase:Utf8View |
| clickbench-q32/default | S033, S354, S465, S494, S612 |  |

## S035

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q31/one | S537, S665 |  |
| clickbench-q32/one | S665 |  |

## S069

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q16/default | S070, S351, S468, S499, S626 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |
| clickbench-q17/default | S070, S284, S351, S626 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |

## S070

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q16/default | S069, S351, S468, S499, S626 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |
| clickbench-q17/default | S069, S284, S351, S626 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |

## S071

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q16/one | S668 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |
| clickbench-q17/one |  | key bytes for SearchPhrase@1 |

## S075

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q15/default | S076, S353, S466, S495, S627 |  |
| derived-from-tpch-q13/default | S076, S176, S273, S314, S358, S399, S441, S496, S562, S618 | o_comment:Utf8 |

## S076

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q15/default | S075, S353, S466, S495, S627 |  |
| derived-from-tpch-q13/default | S075, S176, S273, S314, S358, S399, S441, S496, S562, S618 | o_comment:Utf8 |

## S077

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q15/one | S666 |  |
| derived-from-tpch-q13/one | S175, S271, S542, S641 |  |

## S078

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q04/default | S079, S270, S321, S325, S373, S404, S409, S447, S508, S603, S604 | key bytes for o_orderpriority@0; o_orderpriority:Utf8 |
| derived-from-tpch-q21/default | S079, S246, S276, S279, S280, S314, S325, S370, S375, S376, S387, S392, S405, S426, S428, S473, S507, S565, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S079

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q04/default | S078, S270, S321, S325, S373, S404, S409, S447, S508, S603, S604 | key bytes for o_orderpriority@0; o_orderpriority:Utf8 |
| derived-from-tpch-q21/default | S078, S246, S276, S279, S280, S314, S325, S370, S375, S376, S387, S392, S405, S426, S428, S473, S507, S565, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S080

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q04/one | S268, S549, S553, S647 | key bytes for o_orderpriority@0; o_orderpriority:Utf8 |
| derived-from-tpch-q21/one | S245, S275, S277, S278, S542, S553, S673 | key bytes for s_name@0; s_name:Utf8 |

## S163

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q10/default | S012, S013, S164, S322, S334, S335, S474, S515, S626 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@0; key bytes for MobilePhoneModel@1 |
| clickbench-q13/default | S012, S013, S164, S322, S343, S344, S474, S515, S626 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1 |

## S164

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q10/default | S012, S013, S163, S322, S334, S335, S474, S515, S626 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@0; key bytes for MobilePhoneModel@1 |
| clickbench-q13/default | S012, S013, S163, S322, S343, S344, S474, S515, S626 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1 |

## S165

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q10/one | S014, S550, S674 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@0; key bytes for MobilePhoneModel@1 |
| clickbench-q13/one | S014, S550, S674 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1 |

## S205

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q14/one | S121, S534 |  |
| derived-from-tpch-q17/one | S095, S101, S188, S553 |  |

## S206

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q14/default | S119, S120, S289, S306, S379, S577, S605 | p_type:Utf8 |
| derived-from-tpch-q17/default | S093, S094, S099, S100, S190, S287, S325, S380, S416, S566, S608, S624 | p_brand:Utf8; p_container:Utf8 |

## S267

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/one | S098, S207, S208, S221, S243, S257, S259, S261, S549, S553, S653 | n_name:Utf8; p_mfgr:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |
| derived-from-tpch-q18/one | S107, S108, S239, S241, S553, S672 | c_name:Utf8; key bytes for c_name@1 |

## S269

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |
| derived-from-tpch-q18/default | S105, S106, S109, S240, S242, S325, S372, S407, S472, S506, S561, S563, S573, S608 | c_name:Utf8; key bytes for c_name@1 |

## S281

```json
{
  "input_partitions": [
    1,
    1
  ],
  "operator": "ScalarSubqueryExec",
  "partitions": 1,
  "retained_scalars": [
    [
      {
        "nullable": true,
        "type": "Decimal128(19, 6)",
        "value_byte_bound": 0
      }
    ]
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/one | S023, S092, S237, S526, S546, S652 | c_phone:Utf8 |
| derived-from-tpch-q22/default | S021, S022, S090, S091, S238, S293, S298, S318, S360, S365, S452, S521, S572, S621, S634 | c_phone:Utf8 |

## S282

```json
{
  "input_partitions": [
    1,
    1
  ],
  "operator": "ScalarSubqueryExec",
  "partitions": 1,
  "retained_scalars": [
    [
      {
        "nullable": true,
        "type": "Decimal128(38, 15)",
        "value_byte_bound": 0
      }
    ]
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/one | S112, S115, S193, S211, S213, S223, S551, S553, S643 |  |
| derived-from-tpch-q11/default | S110, S111, S113, S114, S194, S212, S214, S224, S288, S323, S325, S392, S419, S431, S434, S443, S500, S581, S584, S587, S625 | n_name:Utf8 |

## S283

```json
{
  "input_partitions": [
    1,
    1
  ],
  "operator": "ScalarSubqueryExec",
  "partitions": 1,
  "retained_scalars": [
    [
      {
        "nullable": true,
        "type": "Decimal128(38, 4)",
        "value_byte_bound": 0
      }
    ]
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q15/one | S135, S174, S263, S534, S552, S642 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |
| derived-from-tpch-q15/default | S133, S134, S172, S173, S264, S290, S306, S324, S383, S442, S497, S590, S605 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S295

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": []
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q01/default | S048, S049, S285, S596 |  |
| clickbench-q20/default | S048, S049, S285, S638 | URL:Utf8View |

## S321

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |
| derived-from-tpch-q04/default | S078, S079, S270, S325, S373, S404, S409, S447, S508, S603, S604 | key bytes for o_orderpriority@0; o_orderpriority:Utf8 |

## S344

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"SearchPhrase\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q12/default | S081, S082, S329, S474, S515, S638 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0 |
| clickbench-q13/default | S012, S013, S163, S164, S322, S343, S474, S515, S626 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1 |

## S351

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"UserID\", index: 0 }, Column { name: \"SearchPhrase\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q16/default | S069, S070, S468, S499, S626 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |
| clickbench-q17/default | S069, S070, S284, S626 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |

## S354

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"WatchID\", index: 0 }, Column { name: \"ClientIP\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "UInt64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q31/default | S033, S034, S309, S465, S494, S611 | SearchPhrase:Utf8View |
| clickbench-q32/default | S033, S034, S465, S494, S612 |  |

## S369

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_orderkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/default | S129, S196, S274, S306, S310, S325, S361, S398, S402, S462, S501, S605, S614, S625 | c_mktsegment:Utf8 |
| derived-from-tpch-q10/default | S130, S131, S250, S252, S254, S306, S314, S359, S363, S399, S408, S467, S498, S560, S571, S607, S615 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_address@5; key bytes for c_comment@5; key bytes for c_comment@6; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for n_name@8; l_returnflag:Utf8; n_name:Utf8 |

## S457

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q11/default | S001, S002, S154, S155, S308, S336, S337, S486, S610 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@1; key bytes for MobilePhoneModel@2 |
| clickbench-q14/default | S057, S058, S300, S342, S486, S595 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |

## S465

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q31/default | S033, S034, S309, S354, S494, S611 | SearchPhrase:Utf8View |
| clickbench-q32/default | S033, S034, S354, S494, S612 |  |

## S468

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q16/default | S069, S070, S351, S499, S626 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |
| clickbench-q34/default | S081, S082, S350, S499, S638 | URL:Utf8View; key bytes for URL@0 |

## S486

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q11/default | S001, S002, S154, S155, S308, S336, S337, S457, S610 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@1; key bytes for MobilePhoneModel@2 |
| clickbench-q14/default | S057, S058, S300, S342, S457, S595 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |

## S494

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q31/default | S033, S034, S309, S354, S465, S611 | SearchPhrase:Utf8View |
| clickbench-q32/default | S033, S034, S354, S465, S612 |  |

## S499

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q16/default | S069, S070, S351, S468, S626 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |
| clickbench-q34/default | S081, S082, S350, S468, S638 | URL:Utf8View; key bytes for URL@0 |

## S523

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": []
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q01/one | S050 |  |
| clickbench-q20/one | S050 |  |

## S549

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/one | S098, S207, S208, S221, S243, S257, S259, S261, S267, S553, S653 | n_name:Utf8; p_mfgr:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |
| derived-from-tpch-q04/one | S080, S268, S553, S647 | key bytes for o_orderpriority@0; o_orderpriority:Utf8 |

## S569

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"n_nationkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S570

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"n_nationkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |
| derived-from-tpch-q05/default | S142, S143, S189, S192, S219, S234, S314, S325, S384, S390, S395, S399, S406, S424, S430, S451, S512, S559, S564, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |

## S608

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q17/default | S093, S094, S099, S100, S190, S206, S287, S325, S380, S416, S566, S624 | p_brand:Utf8; p_container:Utf8 |
| derived-from-tpch-q18/default | S105, S106, S109, S240, S242, S269, S325, S372, S407, S472, S506, S561, S563, S573 | c_name:Utf8; key bytes for c_name@1 |

## S623

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |
| derived-from-tpch-q16/default | S011, S160, S161, S234, S248, S320, S325, S411, S414, S421, S437, S448, S509, S580, S625 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8; s_comment:Utf8 |

## S657

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q11/one | S003, S156, S536 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@1; key bytes for MobilePhoneModel@2 |
| clickbench-q14/one | S059, S528 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |

## S665

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q31/one | S035, S537 |  |
| clickbench-q32/one | S035 |  |

## S668

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q16/one | S071 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |
| clickbench-q34/one | S083 | URL:Utf8View; key bytes for URL@0 |

## S001

```json
{
  "aggregate": {
    "aggregates": [],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      },
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    null,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q11/default | S002, S154, S155, S308, S336, S337, S457, S486, S610 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@1; key bytes for MobilePhoneModel@2 |

## S002

```json
{
  "aggregate": {
    "aggregates": [],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      },
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    null,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q11/default | S001, S154, S155, S308, S336, S337, S457, S486, S610 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@1; key bytes for MobilePhoneModel@2 |

## S003

```json
{
  "aggregate": {
    "aggregates": [],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      },
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0,
    null,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q11/one | S156, S536, S657 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@1; key bytes for MobilePhoneModel@2 |

## S004

```json
{
  "aggregate": {
    "aggregates": [],
    "keys": [
      {
        "nullable": false,
        "type": "Int32"
      },
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q08/default | S005, S157, S158, S338, S339, S459, S488, S599 |  |

## S005

```json
{
  "aggregate": {
    "aggregates": [],
    "keys": [
      {
        "nullable": false,
        "type": "Int32"
      },
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q08/default | S004, S157, S158, S338, S339, S459, S488, S599 |  |

## S006

```json
{
  "aggregate": {
    "aggregates": [],
    "keys": [
      {
        "nullable": false,
        "type": "Int32"
      },
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q08/one | S159, S659 |  |

## S007

```json
{
  "aggregate": {
    "aggregates": [],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q04/default | S008, S151, S152, S285, S356, S627 |  |

## S008

```json
{
  "aggregate": {
    "aggregates": [],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q04/default | S007, S151, S152, S285, S356, S627 |  |

## S009

```json
{
  "aggregate": {
    "aggregates": [],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q04/one | S153 |  |

## S010

```json
{
  "aggregate": {
    "aggregates": [],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Int32"
      },
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    null,
    null,
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q16/one | S162, S233, S247, S548, S553, S648 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8 |

## S011

```json
{
  "aggregate": {
    "aggregates": [],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Int32"
      },
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "SinglePartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null,
    null,
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q16/default | S160, S161, S234, S248, S320, S325, S411, S414, S421, S437, S448, S509, S580, S623, S625 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8; s_comment:Utf8 |

## S015

```json
{
  "aggregate": {
    "aggregates": [],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q05/default | S016, S169, S170, S285, S357, S638 | SearchPhrase:Utf8View; alias1:Utf8View; key bytes for SearchPhrase@0; key bytes for alias1@0 |

## S016

```json
{
  "aggregate": {
    "aggregates": [],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q05/default | S015, S169, S170, S285, S357, S638 | SearchPhrase:Utf8View; alias1:Utf8View; key bytes for SearchPhrase@0; key bytes for alias1@0 |

## S017

```json
{
  "aggregate": {
    "aggregates": [],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q05/one | S171 | key bytes for SearchPhrase@0 |

## S018

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 6)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q01/default | S019, S296, S381, S449, S510, S593 | key bytes for l_linestatus@1; key bytes for l_linestatus@6; key bytes for l_returnflag@0; key bytes for l_returnflag@5; l_linestatus:Utf8; l_returnflag:Utf8 |

## S019

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 6)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q01/default | S018, S296, S381, S449, S510, S593 | key bytes for l_linestatus@1; key bytes for l_linestatus@6; key bytes for l_returnflag@0; key bytes for l_returnflag@5; l_linestatus:Utf8; l_returnflag:Utf8 |

## S020

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 6)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    null,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q01/one | S524, S649 | key bytes for l_linestatus@6; key bytes for l_returnflag@5; l_linestatus:Utf8; l_returnflag:Utf8 |

## S021

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": true,
        "type": "Utf8"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    8
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/default | S022, S090, S091, S238, S281, S293, S298, S318, S360, S365, S452, S521, S572, S621, S634 | c_phone:Utf8 |

## S022

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": true,
        "type": "Utf8"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    8
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/default | S021, S090, S091, S238, S281, S293, S298, S318, S360, S365, S452, S521, S572, S621, S634 | c_phone:Utf8 |

## S023

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": true,
        "type": "Utf8"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    8
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/one | S092, S237, S281, S526, S546, S652 | c_phone:Utf8 |

## S024

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": true,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q09/default | S025, S340, S461, S491, S598 | count(DISTINCT hits.UserID)[count distinct]:List(Field { data_type: Int64, nullable: true }); distinct values per group in count(DISTINCT hits.UserID) |

## S025

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": true,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q09/default | S024, S340, S461, S491, S598 | count(DISTINCT hits.UserID)[count distinct]:List(Field { data_type: Int64, nullable: true }); distinct values per group in count(DISTINCT hits.UserID) |

## S026

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": true,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q09/one | S661 | distinct values per group in count(DISTINCT hits.UserID) |

## S027

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Final"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q02/default | S028, S291, S594 |  |

## S028

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q02/default | S027, S291, S594 |  |

## S030

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q30/default | S031, S302, S341, S456, S484, S597 | SearchPhrase:Utf8View |

## S031

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q30/default | S030, S302, S341, S456, S484, S597 | SearchPhrase:Utf8View |

## S032

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q30/one | S530, S656 |  |

## S036

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": true,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Utf8View"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "min"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Utf8View"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "min"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q22/default | S037, S326, S346, S477, S518, S635 | SearchPhrase:Utf8View; Title:Utf8View; URL:Utf8View; count(DISTINCT hits.UserID)[count distinct]:List(Field { data_type: Int64, nullable: true }); distinct values per group in count(DISTINCT hits.UserID); key bytes for SearchPhrase@0; key bytes for SearchPhrase@3; min(hits.Title):Utf8View; min(hits.Title)[value]:Utf8View; min(hits.URL):Utf8View; min(hits.URL)[value]:Utf8View; retained extremum bytes in min(hits.Title); retained extremum bytes in min(hits.URL) |

## S037

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": true,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Utf8View"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "min"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Utf8View"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "min"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q22/default | S036, S326, S346, S477, S518, S635 | SearchPhrase:Utf8View; Title:Utf8View; URL:Utf8View; count(DISTINCT hits.UserID)[count distinct]:List(Field { data_type: Int64, nullable: true }); distinct values per group in count(DISTINCT hits.UserID); key bytes for SearchPhrase@0; key bytes for SearchPhrase@3; min(hits.Title):Utf8View; min(hits.Title)[value]:Utf8View; min(hits.URL):Utf8View; min(hits.URL)[value]:Utf8View; retained extremum bytes in min(hits.Title); retained extremum bytes in min(hits.URL) |

## S038

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": true,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Utf8View"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "min"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Utf8View"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "min"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q22/one | S554, S677 | SearchPhrase:Utf8View; Title:Utf8View; URL:Utf8View; distinct values per group in count(DISTINCT hits.UserID); key bytes for SearchPhrase@3; min(hits.Title):Utf8View; min(hits.URL):Utf8View; retained extremum bytes in min(hits.Title); retained extremum bytes in min(hits.URL) |

## S039

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Utf8View"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "min"
      },
      {
        "arguments": [
          {
            "nullable": true,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      }
    ],
    "keys": [
      {
        "nullable": true,
        "type": "Utf8View"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q28/default | S040, S329, S330, S425, S480, S522, S638 | Referer:Utf8View; k:Utf8View; key bytes for regexp_replace(Referer@0, ^https?://(?:www\.)?([^/]+)/.*$, \1); key bytes for regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1"))@0; min(hits.Referer):Utf8View; min(hits.Referer)[value]:Utf8View; regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1")):Utf8View; retained extremum bytes in min(hits.Referer) |

## S040

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Utf8View"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "min"
      },
      {
        "arguments": [
          {
            "nullable": true,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      }
    ],
    "keys": [
      {
        "nullable": true,
        "type": "Utf8View"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q28/default | S039, S329, S330, S425, S480, S522, S638 | Referer:Utf8View; k:Utf8View; key bytes for regexp_replace(Referer@0, ^https?://(?:www\.)?([^/]+)/.*$, \1); key bytes for regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1"))@0; min(hits.Referer):Utf8View; min(hits.Referer)[value]:Utf8View; regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1")):Utf8View; retained extremum bytes in min(hits.Referer) |

## S041

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Utf8View"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "min"
      },
      {
        "arguments": [
          {
            "nullable": true,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      }
    ],
    "keys": [
      {
        "nullable": true,
        "type": "Utf8View"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q28/one | S557, S558, S680 | Referer:Utf8View; key bytes for regexp_replace(Referer@0, ^https?://(?:www\.)?([^/]+)/.*$, \1); min(hits.Referer):Utf8View; regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1")):Utf8View; retained extremum bytes in min(hits.Referer) |

## S042

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Utf8View"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "min"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q21/default | S043, S328, S345, S476, S517, S637 | SearchPhrase:Utf8View; URL:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1; min(hits.URL):Utf8View; min(hits.URL)[value]:Utf8View; retained extremum bytes in min(hits.URL) |

## S043

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Utf8View"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "min"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q21/default | S042, S328, S345, S476, S517, S637 | SearchPhrase:Utf8View; URL:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1; min(hits.URL):Utf8View; min(hits.URL)[value]:Utf8View; retained extremum bytes in min(hits.URL) |

## S044

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Utf8View"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "min"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q21/one | S556, S676 | SearchPhrase:Utf8View; URL:Utf8View; key bytes for SearchPhrase@1; min(hits.URL):Utf8View; retained extremum bytes in min(hits.URL) |

## S045

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": true,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q27/default | S046, S303, S304, S333, S460, S490, S600 | URL:Utf8View |

## S046

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": true,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q27/default | S045, S303, S304, S333, S460, S490, S600 | URL:Utf8View |

## S047

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": true,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q27/one | S531, S532, S660 | URL:Utf8View |

## S051

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    0,
    0,
    null,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q39/default | S052, S327, S348, S454, S482, S632 | CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8("") END:Utf8View; Referer:Utf8View; URL:Utf8View; dst:Utf8View; key bytes for CASE WHEN SearchEngineID@3 = 0 AND AdvEngineID@4 = 0 THEN Referer@1 ELSE  END; key bytes for CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8("") END@3; key bytes for URL@0; key bytes for URL@4; src:Utf8View |

## S052

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    0,
    0,
    null,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q39/default | S051, S327, S348, S454, S482, S632 | CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8("") END:Utf8View; Referer:Utf8View; URL:Utf8View; dst:Utf8View; key bytes for CASE WHEN SearchEngineID@3 = 0 AND AdvEngineID@4 = 0 THEN Referer@1 ELSE  END; key bytes for CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8("") END@3; key bytes for URL@0; key bytes for URL@4; src:Utf8View |

## S053

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0,
    0,
    0,
    null,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q39/one | S555, S654 | CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8("") END:Utf8View; Referer:Utf8View; URL:Utf8View; key bytes for CASE WHEN SearchEngineID@3 = 0 AND AdvEngineID@4 = 0 THEN Referer@1 ELSE  END; key bytes for URL@0 |

## S054

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Int16"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q41/default | S055, S299, S355, S455, S483, S628 |  |

## S055

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Int16"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q41/default | S054, S299, S355, S455, S483, S628 |  |

## S056

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Int16"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q41/one | S527, S655 |  |

## S057

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q14/default | S058, S300, S342, S457, S486, S595 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |

## S058

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q14/default | S057, S300, S342, S457, S486, S595 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |

## S059

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q14/one | S528, S657 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |

## S060

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q07/default | S061, S301, S331, S439, S485, S596 |  |

## S061

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q07/default | S060, S301, S331, S439, S485, S596 |  |

## S062

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q07/one | S529, S639 |  |

## S063

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q35/default | S064, S332, S458, S487, S601 |  |

## S064

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q35/default | S063, S332, S458, S487, S601 |  |

## S065

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q35/one | S658 |  |

## S066

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Date32"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q40/default | S067, S315, S349, S463, S492, S629 |  |

## S067

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Date32"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q40/default | S066, S315, S349, S463, S492, S629 |  |

## S068

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Date32"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q40/one | S543, S663 |  |

## S072

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": true,
        "type": "Int32"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    0,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q18/default | S073, S352, S471, S502, S619 | SearchPhrase:Utf8View; key bytes for SearchPhrase@2 |

## S073

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": true,
        "type": "Int32"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    0,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q18/default | S072, S352, S471, S502, S619 | SearchPhrase:Utf8View; key bytes for SearchPhrase@2 |

## S074

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": true,
        "type": "Int32"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0,
    0,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q18/one | S671 | SearchPhrase:Utf8View; key bytes for SearchPhrase@2 |

## S084

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": true,
        "type": "Timestamp(Second, None)"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q42/default | S085, S325, S366, S479, S520, S620 |  |

## S085

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": true,
        "type": "Timestamp(Second, None)"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q42/default | S084, S325, S366, S479, S520, S620 |  |

## S086

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "literal 1",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": true,
        "type": "Timestamp(Second, None)"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q42/one | S553, S679 |  |

## S087

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Date32"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "max"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Date32"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "min"
      }
    ],
    "keys": [],
    "mode": "Final"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q06/default | S088, S286, S633 |  |

## S088

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Date32"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "max"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Date32"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "min"
      }
    ],
    "keys": [],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q06/default | S087, S286, S633 |  |

## S090

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      }
    ],
    "keys": [],
    "mode": "Final"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/default | S021, S022, S091, S238, S281, S293, S298, S318, S360, S365, S452, S521, S572, S621, S634 | c_phone:Utf8 |

## S091

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      }
    ],
    "keys": [],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/default | S021, S022, S090, S238, S281, S293, S298, S318, S360, S365, S452, S521, S572, S621, S634 | c_phone:Utf8 |

## S092

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      }
    ],
    "keys": [],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/one | S023, S237, S281, S526, S546, S652 | c_phone:Utf8 |

## S093

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q17/default | S094, S099, S100, S190, S206, S287, S325, S380, S416, S566, S608, S624 | p_brand:Utf8; p_container:Utf8 |

## S094

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q17/default | S093, S099, S100, S190, S206, S287, S325, S380, S416, S566, S608, S624 | p_brand:Utf8; p_container:Utf8 |

## S095

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q17/one | S101, S188, S205, S553 |  |

## S096

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "min"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S097

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "min"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S098

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "min"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/one | S207, S208, S221, S243, S257, S259, S261, S267, S549, S553, S653 | n_name:Utf8; p_mfgr:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S099

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Final"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q17/default | S093, S094, S100, S190, S206, S287, S325, S380, S416, S566, S608, S624 | p_brand:Utf8; p_container:Utf8 |

## S100

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q17/default | S093, S094, S099, S190, S206, S287, S325, S380, S416, S566, S608, S624 | p_brand:Utf8; p_container:Utf8 |

## S101

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q17/one | S095, S188, S205, S553 |  |

## S102

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/default | S103, S227, S228, S256, S266, S313, S325, S377, S392, S416, S417, S422, S436, S450, S511, S579, S585, S616, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |

## S103

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/default | S102, S227, S228, S256, S266, S313, S325, S377, S392, S416, S417, S422, S436, S450, S511, S579, S585, S616, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |

## S104

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/one | S225, S226, S255, S265, S541, S553, S650 | s_address:Utf8; s_name:Utf8 |

## S105

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q18/default | S106, S109, S240, S242, S269, S325, S372, S407, S472, S506, S561, S563, S573, S608 | c_name:Utf8; key bytes for c_name@1 |

## S106

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q18/default | S105, S109, S240, S242, S269, S325, S372, S407, S472, S506, S561, S563, S573, S608 | c_name:Utf8; key bytes for c_name@1 |

## S107

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q18/one | S108, S239, S241, S267, S553, S672 | c_name:Utf8; key bytes for c_name@1 |

## S108

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Date32"
      },
      {
        "nullable": false,
        "type": "Decimal128(15, 2)"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    null,
    0,
    0,
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q18/one | S107, S239, S241, S267, S553, S672 | c_name:Utf8; key bytes for c_name@1 |

## S109

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(15, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Date32"
      },
      {
        "nullable": false,
        "type": "Decimal128(15, 2)"
      }
    ],
    "mode": "SinglePartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null,
    0,
    0,
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q18/default | S105, S106, S240, S242, S269, S325, S372, S407, S472, S506, S561, S563, S573, S608 | c_name:Utf8; key bytes for c_name@1 |

## S110

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(26, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Final"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/default | S111, S113, S114, S194, S212, S214, S224, S282, S288, S323, S325, S392, S419, S431, S434, S443, S500, S581, S584, S587, S625 | n_name:Utf8 |

## S111

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(26, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/default | S110, S113, S114, S194, S212, S214, S224, S282, S288, S323, S325, S392, S419, S431, S434, S443, S500, S581, S584, S587, S625 | n_name:Utf8 |

## S112

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(26, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/one | S115, S193, S211, S213, S223, S282, S551, S553, S643 |  |

## S113

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(26, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/default | S110, S111, S114, S194, S212, S214, S224, S282, S288, S323, S325, S392, S419, S431, S434, S443, S500, S581, S584, S587, S625 | n_name:Utf8 |

## S114

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(26, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/default | S110, S111, S113, S194, S212, S214, S224, S282, S288, S323, S325, S392, S419, S431, S434, S443, S500, S581, S584, S587, S625 | n_name:Utf8 |

## S115

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(26, 2)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/one | S112, S193, S211, S213, S223, S282, S551, S553, S643 |  |

## S116

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(31, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Final"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q06/default | S117, S290, S297, S592 |  |

## S117

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(31, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q06/default | S116, S290, S297, S592 |  |

## S118

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(31, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q06/one | S525 |  |

## S119

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Final"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q14/default | S120, S206, S289, S306, S379, S577, S605 | p_type:Utf8 |

## S120

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q14/default | S119, S206, S289, S306, S379, S577, S605 | p_type:Utf8 |

## S121

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q14/one | S205, S534 |  |

## S122

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S123

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S124

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/one | S179, S183, S185, S203, S218, S272, S539, S553, S640 | n_name:Utf8 |

## S125

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Final"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q19/default | S126, S202, S290, S305, S319, S378, S413, S606, S622 | l_shipinstruct:Utf8; l_shipmode:Utf8; p_brand:Utf8; p_container:Utf8 |

## S126

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q19/default | S125, S202, S290, S305, S319, S378, S413, S606, S622 | l_shipinstruct:Utf8; l_shipmode:Utf8; p_brand:Utf8; p_container:Utf8 |

## S127

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q19/one | S201, S533, S547 | p_brand:Utf8; p_container:Utf8 |

## S128

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Date32"
      },
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0,
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/one | S195, S272, S534, S538, S553, S662 |  |

## S129

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Date32"
      },
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "SinglePartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    0,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/default | S196, S274, S306, S310, S325, S361, S369, S398, S402, S462, S501, S605, S614, S625 | c_mktsegment:Utf8 |

## S130

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Decimal128(15, 2)"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    null,
    0,
    null,
    null,
    null,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q10/default | S131, S250, S252, S254, S306, S314, S359, S363, S369, S399, S408, S467, S498, S560, S571, S607, S615 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_address@5; key bytes for c_comment@5; key bytes for c_comment@6; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for n_name@8; l_returnflag:Utf8; n_name:Utf8 |

## S131

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Decimal128(15, 2)"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    null,
    0,
    null,
    null,
    null,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q10/default | S130, S250, S252, S254, S306, S314, S359, S363, S369, S399, S408, S467, S498, S560, S571, S607, S615 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_address@5; key bytes for c_comment@5; key bytes for c_comment@6; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for n_name@8; l_returnflag:Utf8; n_name:Utf8 |

## S132

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Decimal128(15, 2)"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0,
    null,
    0,
    null,
    null,
    null,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q10/one | S249, S251, S253, S534, S542, S667 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_comment@5; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@8; n_name:Utf8 |

## S133

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q15/default | S134, S172, S173, S264, S283, S290, S306, S324, S383, S442, S497, S590, S605 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S134

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q15/default | S133, S172, S173, S264, S283, S290, S306, S324, S383, S442, S497, S590, S605 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S135

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q15/one | S174, S263, S283, S534, S552, S642 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S136

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/default | S137, S182, S200, S230, S232, S274, S325, S367, S388, S389, S397, S416, S433, S446, S505, S567, S571, S574, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |

## S137

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/default | S136, S182, S200, S230, S232, S274, S325, S367, S388, S389, S397, S416, S433, S446, S505, S567, S571, S574, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |

## S138

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    null,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/one | S181, S199, S229, S231, S272, S553, S646 | key bytes for nation@0; nation:Utf8 |

## S139

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    7,
    7,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/default | S140, S178, S198, S216, S234, S312, S317, S362, S374, S385, S391, S401, S427, S438, S445, S504, S559, S575, S587, S617, S625 | n_name:Utf8 |

## S140

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    7,
    7,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/default | S139, S178, S198, S216, S234, S312, S317, S362, S374, S385, S391, S401, S427, S438, S445, S504, S559, S575, S587, S617, S625 | n_name:Utf8 |

## S141

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    7,
    7,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/one | S177, S197, S215, S233, S540, S545, S645 |  |

## S142

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S143, S189, S192, S219, S234, S314, S325, S384, S390, S395, S399, S406, S424, S430, S451, S512, S559, S564, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |

## S143

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S142, S189, S192, S219, S234, S314, S325, S384, S390, S395, S399, S406, S424, S430, S451, S512, S559, S564, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |

## S144

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    null
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/one | S187, S191, S217, S233, S542, S553, S651 | key bytes for n_name@2; n_name:Utf8 |

## S145

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      }
    ],
    "keys": [],
    "mode": "Final"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q03/default | S146, S294, S627 |  |

## S146

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Float64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "avg"
      }
    ],
    "keys": [],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q03/default | S145, S294, S627 |  |

## S148

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Final"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q29/default | S149, S292, S596 |  |

## S149

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q29/default | S148, S292, S596 |  |

## S151

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [],
    "mode": "Final"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q04/default | S007, S008, S152, S285, S356, S627 |  |

## S152

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q04/default | S007, S008, S151, S285, S356, S627 |  |

## S153

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q04/one | S009 |  |

## S154

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q11/default | S001, S002, S155, S308, S336, S337, S457, S486, S610 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@1; key bytes for MobilePhoneModel@2 |

## S155

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q11/default | S001, S002, S154, S308, S336, S337, S457, S486, S610 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@1; key bytes for MobilePhoneModel@2 |

## S156

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int16"
      },
      {
        "nullable": false,
        "type": "Utf8View"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0,
    null
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q11/one | S003, S536, S657 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@1; key bytes for MobilePhoneModel@2 |

## S157

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q08/default | S004, S005, S158, S338, S339, S459, S488, S599 |  |

## S158

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q08/default | S004, S005, S157, S338, S339, S459, S488, S599 |  |

## S159

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q08/one | S006, S659 |  |

## S160

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null,
    null,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q16/default | S011, S161, S234, S248, S320, S325, S411, S414, S421, S437, S448, S509, S580, S623, S625 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8; s_comment:Utf8 |

## S161

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    null,
    null,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q16/default | S011, S160, S234, S248, S320, S325, S411, S414, S421, S437, S448, S509, S580, S623, S625 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8; s_comment:Utf8 |

## S162

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Utf8"
      },
      {
        "nullable": false,
        "type": "Int32"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    null,
    null,
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q16/one | S010, S233, S247, S548, S553, S648 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8 |

## S166

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      }
    ],
    "mode": "FinalPartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    4
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q12/default | S167, S236, S316, S371, S382, S444, S503, S576, S602 | l_shipmode:Utf8; o_orderpriority:Utf8 |

## S167

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      }
    ],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    4
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q12/default | S166, S236, S316, S371, S382, S444, S503, S576, S602 | l_shipmode:Utf8; o_orderpriority:Utf8 |

## S168

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      },
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "sum"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Utf8"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    4
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q12/one | S235, S544, S644 |  |

## S169

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Utf8View"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [],
    "mode": "Final"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q05/default | S015, S016, S170, S285, S357, S638 | SearchPhrase:Utf8View; alias1:Utf8View; key bytes for SearchPhrase@0; key bytes for alias1@0 |

## S170

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Utf8View"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q05/default | S015, S016, S169, S285, S357, S638 | SearchPhrase:Utf8View; alias1:Utf8View; key bytes for SearchPhrase@0; key bytes for alias1@0 |

## S171

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": false,
            "role": "other input/expression",
            "type": "Utf8View"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q05/one | S017 | key bytes for SearchPhrase@0 |

## S172

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": true,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "max"
      }
    ],
    "keys": [],
    "mode": "Final"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q15/default | S133, S134, S173, S264, S283, S290, S306, S324, S383, S442, S497, S590, S605 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S173

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": true,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "max"
      }
    ],
    "keys": [],
    "mode": "Partial"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q15/default | S133, S134, S172, S264, S283, S290, S306, S324, S383, S442, S497, S590, S605 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S174

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": true,
            "role": "other input/expression",
            "type": "Decimal128(38, 4)"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "max"
      }
    ],
    "keys": [],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q15/one | S135, S263, S283, S534, S552, S642 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S175

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": true,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "Single"
  },
  "input_partitions": [
    1
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 1,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q13/one | S077, S271, S542, S641 |  |

## S176

```json
{
  "aggregate": {
    "aggregates": [
      {
        "arguments": [
          {
            "nullable": true,
            "role": "other input/expression",
            "type": "Int64"
          }
        ],
        "distinct": false,
        "filter": null,
        "function": "count"
      }
    ],
    "keys": [
      {
        "nullable": false,
        "type": "Int64"
      }
    ],
    "mode": "SinglePartitioned"
  },
  "input_partitions": [
    12
  ],
  "key_value_bounds": [
    0
  ],
  "operator": "AggregateExec",
  "partitions": 12,
  "temporary_files": "enabled"
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q13/default | S075, S076, S273, S314, S358, S399, S441, S496, S562, S618 | o_comment:Utf8 |

## S177

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 7
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/one | S141, S197, S215, S233, S540, S545, S645 |  |

## S178

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 7
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/default | S139, S140, S198, S216, S234, S312, S317, S362, S374, S385, S391, S401, S427, S438, S445, S504, S559, S575, S587, S617, S625 | n_name:Utf8 |

## S179

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/one | S124, S183, S185, S203, S218, S272, S539, S553, S640 | n_name:Utf8 |

## S180

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S181

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/one | S138, S199, S229, S231, S272, S553, S646 | key bytes for nation@0; nation:Utf8 |

## S182

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/default | S136, S137, S200, S230, S232, S274, S325, S367, S388, S389, S397, S416, S433, S446, S505, S567, S571, S574, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |

## S183

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/one | S124, S179, S185, S203, S218, S272, S539, S553, S640 | n_name:Utf8 |

## S184

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S180, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S185

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/one | S124, S179, S183, S203, S218, S272, S539, S553, S640 | n_name:Utf8 |

## S186

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S180, S184, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S187

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/one | S144, S191, S217, S233, S542, S553, S651 | key bytes for n_name@2; n_name:Utf8 |

## S188

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q17/one | S095, S101, S205, S553 |  |

## S189

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S142, S143, S192, S219, S234, S314, S325, S384, S390, S395, S399, S406, S424, S430, S451, S512, S559, S564, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |

## S190

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q17/default | S093, S094, S099, S100, S206, S287, S325, S380, S416, S566, S608, S624 | p_brand:Utf8; p_container:Utf8 |

## S191

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/one | S144, S187, S217, S233, S542, S553, S651 | key bytes for n_name@2; n_name:Utf8 |

## S192

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S142, S143, S189, S219, S234, S314, S325, S384, S390, S395, S399, S406, S424, S430, S451, S512, S559, S564, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |

## S193

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/one | S112, S115, S211, S213, S223, S282, S551, S553, S643 |  |

## S194

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/default | S110, S111, S113, S114, S212, S214, S224, S282, S288, S323, S325, S392, S419, S431, S434, S443, S500, S581, S584, S587, S625 | n_name:Utf8 |

## S195

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/one | S128, S272, S534, S538, S553, S662 |  |

## S196

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/default | S129, S274, S306, S310, S325, S361, S369, S398, S402, S462, S501, S605, S614, S625 | c_mktsegment:Utf8 |

## S197

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/one | S141, S177, S215, S233, S540, S545, S645 |  |

## S198

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/default | S139, S140, S178, S216, S234, S312, S317, S362, S374, S385, S391, S401, S427, S438, S445, S504, S559, S575, S587, S617, S625 | n_name:Utf8 |

## S199

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/one | S138, S181, S229, S231, S272, S553, S646 | key bytes for nation@0; nation:Utf8 |

## S200

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/default | S136, S137, S182, S230, S232, S274, S325, S367, S388, S389, S397, S416, S433, S446, S505, S567, S571, S574, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |

## S201

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q19/one | S127, S533, S547 | p_brand:Utf8; p_container:Utf8 |

## S202

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q19/default | S125, S126, S290, S305, S319, S378, S413, S606, S622 | l_shipinstruct:Utf8; l_shipmode:Utf8; p_brand:Utf8; p_container:Utf8 |

## S203

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/one | S124, S179, S183, S185, S218, S272, S539, S553, S640 | n_name:Utf8 |

## S204

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S207

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/one | S098, S208, S221, S243, S257, S259, S261, S267, S549, S553, S653 | n_name:Utf8; p_mfgr:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S208

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/one | S098, S207, S221, S243, S257, S259, S261, S267, S549, S553, S653 | n_name:Utf8; p_mfgr:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S209

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S210

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S211

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/one | S112, S115, S193, S213, S223, S282, S551, S553, S643 |  |

## S212

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/default | S110, S111, S113, S114, S194, S214, S224, S282, S288, S323, S325, S392, S419, S431, S434, S443, S500, S581, S584, S587, S625 | n_name:Utf8 |

## S213

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/one | S112, S115, S193, S211, S223, S282, S551, S553, S643 |  |

## S214

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/default | S110, S111, S113, S114, S194, S212, S224, S282, S288, S323, S325, S392, S419, S431, S434, S443, S500, S581, S584, S587, S625 | n_name:Utf8 |

## S215

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/one | S141, S177, S197, S233, S540, S545, S645 |  |

## S216

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/default | S139, S140, S178, S198, S234, S312, S317, S362, S374, S385, S391, S401, S427, S438, S445, S504, S559, S575, S587, S617, S625 | n_name:Utf8 |

## S217

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ],
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/one | S144, S187, S191, S233, S542, S553, S651 | key bytes for n_name@2; n_name:Utf8 |

## S218

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/one | S124, S179, S183, S185, S203, S272, S539, S553, S640 | n_name:Utf8 |

## S219

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ],
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S142, S143, S189, S192, S234, S314, S325, S384, S390, S395, S399, S406, S424, S430, S451, S512, S559, S564, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |

## S220

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S221

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/one | S098, S207, S208, S243, S257, S259, S261, S267, S549, S553, S653 | n_name:Utf8; p_mfgr:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S222

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S223

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/one | S112, S115, S193, S211, S213, S282, S551, S553, S643 |  |

## S224

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/default | S110, S111, S113, S114, S194, S212, S214, S282, S288, S323, S325, S392, S419, S431, S434, S443, S500, S581, S584, S587, S625 | n_name:Utf8 |

## S225

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ],
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/one | S104, S226, S255, S265, S541, S553, S650 | s_address:Utf8; s_name:Utf8 |

## S226

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/one | S104, S225, S255, S265, S541, S553, S650 | s_address:Utf8; s_name:Utf8 |

## S227

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ],
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/default | S102, S103, S228, S256, S266, S313, S325, S377, S392, S416, S417, S422, S436, S450, S511, S579, S585, S616, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |

## S228

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/default | S102, S103, S227, S256, S266, S313, S325, S377, S392, S416, S417, S422, S436, S450, S511, S579, S585, S616, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |

## S229

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ],
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/one | S138, S181, S199, S231, S272, S553, S646 | key bytes for nation@0; nation:Utf8 |

## S230

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ],
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/default | S136, S137, S182, S200, S232, S274, S325, S367, S388, S389, S397, S416, S433, S446, S505, S567, S571, S574, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |

## S231

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/one | S138, S181, S199, S229, S272, S553, S646 | key bytes for nation@0; nation:Utf8 |

## S232

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/default | S136, S137, S182, S200, S230, S274, S325, S367, S388, S389, S397, S416, S433, S446, S505, S567, S571, S574, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |

## S235

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 4
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q12/one | S168, S544, S644 |  |

## S236

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 4
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q12/default | S166, S167, S316, S371, S382, S444, S503, S576, S602 | l_shipmode:Utf8; o_orderpriority:Utf8 |

## S237

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftAnti",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/one | S023, S092, S281, S526, S546, S652 | c_phone:Utf8 |

## S238

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftAnti",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/default | S021, S022, S090, S091, S281, S293, S298, S318, S360, S365, S452, S521, S572, S621, S634 | c_phone:Utf8 |

## S239

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q18/one | S107, S108, S241, S267, S553, S672 | c_name:Utf8; key bytes for c_name@1 |

## S240

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q18/default | S105, S106, S109, S242, S269, S325, S372, S407, S472, S506, S561, S563, S573, S608 | c_name:Utf8; key bytes for c_name@1 |

## S241

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q18/one | S107, S108, S239, S267, S553, S672 | c_name:Utf8; key bytes for c_name@1 |

## S242

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q18/default | S105, S106, S109, S240, S269, S325, S372, S407, S472, S506, S561, S563, S573, S608 | c_name:Utf8; key bytes for c_name@1 |

## S243

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/one | S098, S207, S208, S221, S257, S259, S261, S267, S549, S553, S653 | n_name:Utf8; p_mfgr:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S244

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S245

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/one | S080, S275, S277, S278, S542, S553, S673 | key bytes for s_name@0; s_name:Utf8 |

## S246

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/default | S078, S079, S276, S279, S280, S314, S325, S370, S375, S376, S387, S392, S405, S426, S428, S473, S507, S565, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S247

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftAnti",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q16/one | S010, S162, S233, S548, S553, S648 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8 |

## S248

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftAnti",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q16/default | S011, S160, S161, S234, S320, S325, S411, S414, S421, S437, S448, S509, S580, S623, S625 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8; s_comment:Utf8 |

## S249

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q10/one | S132, S251, S253, S534, S542, S667 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_comment@5; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@8; n_name:Utf8 |

## S250

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q10/default | S130, S131, S252, S254, S306, S314, S359, S363, S369, S399, S408, S467, S498, S560, S571, S607, S615 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_address@5; key bytes for c_comment@5; key bytes for c_comment@6; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for n_name@8; l_returnflag:Utf8; n_name:Utf8 |

## S251

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q10/one | S132, S249, S253, S534, S542, S667 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_comment@5; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@8; n_name:Utf8 |

## S252

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q10/default | S130, S131, S250, S254, S306, S314, S359, S363, S369, S399, S408, S467, S498, S560, S571, S607, S615 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_address@5; key bytes for c_comment@5; key bytes for c_comment@6; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for n_name@8; l_returnflag:Utf8; n_name:Utf8 |

## S253

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q10/one | S132, S249, S251, S534, S542, S667 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_comment@5; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@8; n_name:Utf8 |

## S254

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q10/default | S130, S131, S250, S252, S306, S314, S359, S363, S369, S399, S408, S467, S498, S560, S571, S607, S615 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_address@5; key bytes for c_comment@5; key bytes for c_comment@6; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for n_name@8; l_returnflag:Utf8; n_name:Utf8 |

## S255

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/one | S104, S225, S226, S265, S541, S553, S650 | s_address:Utf8; s_name:Utf8 |

## S256

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/default | S102, S103, S227, S228, S266, S313, S325, S377, S392, S416, S417, S422, S436, S450, S511, S579, S585, S616, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |

## S257

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/one | S098, S207, S208, S221, S243, S259, S261, S267, S549, S553, S653 | n_name:Utf8; p_mfgr:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S258

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S259

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/one | S098, S207, S208, S221, S243, S257, S261, S267, S549, S553, S653 | n_name:Utf8; p_mfgr:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S260

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S261

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ],
    [
      "Decimal128(15, 2)",
      "Decimal128(15, 2)"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/one | S098, S207, S208, S221, S243, S257, S259, S267, S549, S553, S653 | n_name:Utf8; p_mfgr:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S262

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ],
    [
      "Decimal128(15, 2)",
      "Decimal128(15, 2)"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S263

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q15/one | S135, S174, S283, S534, S552, S642 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S264

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Inner",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q15/default | S133, S134, S172, S173, S283, S290, S306, S324, S383, S442, S497, S590, S605 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S265

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/one | S104, S225, S226, S255, S541, S553, S650 | s_address:Utf8; s_name:Utf8 |

## S266

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/default | S102, S103, S227, S228, S256, S313, S325, S377, S392, S416, S417, S422, S436, S450, S511, S579, S585, S616, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |

## S268

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q04/one | S080, S549, S553, S647 | key bytes for o_orderpriority@0; o_orderpriority:Utf8 |

## S270

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q04/default | S078, S079, S321, S325, S373, S404, S409, S447, S508, S603, S604 | key bytes for o_orderpriority@0; o_orderpriority:Utf8 |

## S271

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "Left",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q13/one | S077, S175, S542, S641 |  |

## S273

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "Left",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q13/default | S075, S076, S176, S314, S358, S399, S441, S496, S562, S618 | o_comment:Utf8 |

## S275

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/one | S080, S245, S277, S278, S542, S553, S673 | key bytes for s_name@0; s_name:Utf8 |

## S276

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/default | S078, S079, S246, S279, S280, S314, S325, S370, S375, S376, S387, S392, S405, S426, S428, S473, S507, S565, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S277

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftAnti",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/one | S080, S245, S275, S278, S542, S553, S673 | key bytes for s_name@0; s_name:Utf8 |

## S278

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    1,
    1
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "CollectLeft",
  "operator": "HashJoinExec",
  "partitions": 1
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/one | S080, S245, S275, S277, S542, S553, S673 | key bytes for s_name@0; s_name:Utf8 |

## S279

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftAnti",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/default | S078, S079, S246, S276, S280, S314, S325, S370, S375, S376, S387, S392, S405, S426, S428, S473, S507, S565, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S280

```json
{
  "build_payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "input_partitions": [
    12,
    12
  ],
  "join_type": "LeftSemi",
  "keys": [
    [
      "Int64",
      "Int64"
    ]
  ],
  "mode": "Partitioned",
  "operator": "HashJoinExec",
  "partitions": 12
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/default | S078, S079, S246, S276, S279, S314, S325, S370, S375, S376, S387, S392, S405, S426, S428, S473, S507, S565, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S284

```json
{
  "input_partitions": [
    12
  ],
  "operator": "CoalescePartitionsExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q17/default | S069, S070, S351, S626 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |

## S286

```json
{
  "input_partitions": [
    12
  ],
  "operator": "CoalescePartitionsExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": true,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q06/default | S087, S088, S633 |  |

## S287

```json
{
  "input_partitions": [
    12
  ],
  "operator": "CoalescePartitionsExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": true,
      "type": "Decimal128(25, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q17/default | S093, S094, S099, S100, S190, S206, S325, S380, S416, S566, S608, S624 | p_brand:Utf8; p_container:Utf8 |

## S288

```json
{
  "input_partitions": [
    12
  ],
  "operator": "CoalescePartitionsExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": true,
      "type": "Decimal128(36, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/default | S110, S111, S113, S114, S194, S212, S214, S224, S282, S323, S325, S392, S419, S431, S434, S443, S500, S581, S584, S587, S625 | n_name:Utf8 |

## S289

```json
{
  "input_partitions": [
    12
  ],
  "operator": "CoalescePartitionsExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q14/default | S119, S120, S206, S306, S379, S577, S605 | p_type:Utf8 |

## S291

```json
{
  "input_partitions": [
    12
  ],
  "operator": "CoalescePartitionsExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "UInt64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q02/default | S027, S028, S594 |  |

## S292

```json
{
  "input_partitions": [
    12
  ],
  "operator": "CoalescePartitionsExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q29/default | S148, S149, S596 |  |

## S293

```json
{
  "input_partitions": [
    12
  ],
  "operator": "CoalescePartitionsExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": true,
      "type": "UInt64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/default | S021, S022, S090, S091, S238, S281, S298, S318, S360, S365, S452, S521, S572, S621, S634 | c_phone:Utf8 |

## S294

```json
{
  "input_partitions": [
    12
  ],
  "operator": "CoalescePartitionsExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": true,
      "type": "UInt64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q03/default | S145, S146, S627 |  |

## S296

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q01/default | S018, S019, S381, S449, S510, S593 | key bytes for l_linestatus@1; key bytes for l_linestatus@6; key bytes for l_returnflag@0; key bytes for l_returnflag@5; l_linestatus:Utf8; l_returnflag:Utf8 |

## S297

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q06/default | S116, S117, S290, S592 |  |

## S298

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/default | S021, S022, S090, S091, S238, S281, S293, S318, S360, S365, S452, S521, S572, S621, S634 | c_phone:Utf8 |

## S299

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q41/default | S054, S055, S355, S455, S483, S628 |  |

## S300

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q14/default | S057, S058, S342, S457, S486, S595 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |

## S301

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q07/default | S060, S061, S331, S439, S485, S596 |  |

## S302

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q30/default | S030, S031, S341, S456, S484, S597 | SearchPhrase:Utf8View |

## S303

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q27/default | S045, S046, S304, S333, S460, S490, S600 | URL:Utf8View |

## S304

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q27/default | S045, S046, S303, S333, S460, S490, S600 | URL:Utf8View |

## S305

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q19/default | S125, S126, S202, S290, S319, S378, S413, S606, S622 | l_shipinstruct:Utf8; l_shipmode:Utf8; p_brand:Utf8; p_container:Utf8 |

## S307

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "UInt16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q23/default | S464, S493, S609 | BrowserCountry:Utf8View; BrowserLanguage:Utf8View; FlashMinor2:Utf8View; FromTag:Utf8View; HitColor:Utf8View; MobilePhoneModel:Utf8View; OpenstatAdID:Utf8View; OpenstatCampaignID:Utf8View; OpenstatServiceName:Utf8View; OpenstatSourceID:Utf8View; OriginalURL:Utf8View; PageCharset:Utf8View; ParamCurrency:Utf8View; ParamOrderID:Utf8View; Params:Utf8View; Referer:Utf8View; SearchPhrase:Utf8View; SocialAction:Utf8View; SocialNetwork:Utf8View; SocialSourcePage:Utf8View; Title:Utf8View; URL:Utf8View; UTMCampaign:Utf8View; UTMContent:Utf8View; UTMMedium:Utf8View; UTMSource:Utf8View; UTMTerm:Utf8View; UserAgentMinor:Utf8View |

## S308

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q11/default | S001, S002, S154, S155, S336, S337, S457, S486, S610 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@1; key bytes for MobilePhoneModel@2 |

## S309

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q31/default | S033, S034, S354, S465, S494, S611 | SearchPhrase:Utf8View |

## S310

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/default | S129, S196, S274, S306, S325, S361, S369, S398, S402, S462, S501, S605, S614, S625 | c_mktsegment:Utf8 |

## S311

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S312

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/default | S139, S140, S178, S198, S216, S234, S317, S362, S374, S385, S391, S401, S427, S438, S445, S504, S559, S575, S587, S617, S625 | n_name:Utf8 |

## S313

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/default | S102, S103, S227, S228, S256, S266, S325, S377, S392, S416, S417, S422, S436, S450, S511, S579, S585, S616, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |

## S315

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "UInt16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q40/default | S066, S067, S349, S463, S492, S629 |  |

## S316

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 4
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q12/default | S166, S167, S236, S371, S382, S444, S503, S576, S602 | l_shipmode:Utf8; o_orderpriority:Utf8 |

## S317

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 7
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/default | S139, S140, S178, S198, S216, S234, S312, S362, S374, S385, S391, S401, S427, S438, S445, S504, S559, S575, S587, S617, S625 | n_name:Utf8 |

## S318

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/default | S021, S022, S090, S091, S238, S281, S293, S298, S360, S365, S452, S521, S572, S621, S634 | c_phone:Utf8 |

## S319

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q19/default | S125, S126, S202, S290, S305, S378, S413, S606, S622 | l_shipinstruct:Utf8; l_shipmode:Utf8; p_brand:Utf8; p_container:Utf8 |

## S320

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q16/default | S011, S160, S161, S234, S248, S325, S411, S414, S421, S437, S448, S509, S580, S623, S625 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8; s_comment:Utf8 |

## S323

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(36, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/default | S110, S111, S113, S114, S194, S212, S214, S224, S282, S288, S325, S392, S419, S431, S434, S443, S500, S581, S584, S587, S625 | n_name:Utf8 |

## S324

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q15/default | S133, S134, S172, S173, S264, S283, S290, S306, S383, S442, S497, S590, S605 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S326

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q22/default | S036, S037, S346, S477, S518, S635 | SearchPhrase:Utf8View; Title:Utf8View; URL:Utf8View; count(DISTINCT hits.UserID)[count distinct]:List(Field { data_type: Int64, nullable: true }); distinct values per group in count(DISTINCT hits.UserID); key bytes for SearchPhrase@0; key bytes for SearchPhrase@3; min(hits.Title):Utf8View; min(hits.Title)[value]:Utf8View; min(hits.URL):Utf8View; min(hits.URL)[value]:Utf8View; retained extremum bytes in min(hits.Title); retained extremum bytes in min(hits.URL) |

## S327

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q39/default | S051, S052, S348, S454, S482, S632 | CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8("") END:Utf8View; Referer:Utf8View; URL:Utf8View; dst:Utf8View; key bytes for CASE WHEN SearchEngineID@3 = 0 AND AdvEngineID@4 = 0 THEN Referer@1 ELSE  END; key bytes for CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8("") END@3; key bytes for URL@0; key bytes for URL@4; src:Utf8View |

## S328

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q21/default | S042, S043, S345, S476, S517, S637 | SearchPhrase:Utf8View; URL:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1; min(hits.URL):Utf8View; min(hits.URL)[value]:Utf8View; retained extremum bytes in min(hits.URL) |

## S330

```json
{
  "input_partitions": [
    12
  ],
  "operator": "FilterExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q28/default | S039, S040, S329, S425, S480, S522, S638 | Referer:Utf8View; k:Utf8View; key bytes for regexp_replace(Referer@0, ^https?://(?:www\.)?([^/]+)/.*$, \1); key bytes for regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1"))@0; min(hits.Referer):Utf8View; min(hits.Referer)[value]:Utf8View; regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1")):Utf8View; retained extremum bytes in min(hits.Referer) |

## S331

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"AdvEngineID\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q07/default | S060, S061, S301, S439, S485, S596 |  |

## S332

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"ClientIP\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q35/default | S063, S064, S458, S487, S601 |  |

## S333

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"CounterID\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "UInt64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q27/default | S045, S046, S303, S304, S460, S490, S600 | URL:Utf8View |

## S334

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"MobilePhoneModel\", index: 0 }, Column { name: \"alias1\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q10/default | S012, S013, S163, S164, S322, S335, S474, S515, S626 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@0; key bytes for MobilePhoneModel@1 |

## S335

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"MobilePhoneModel\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q10/default | S012, S013, S163, S164, S322, S334, S474, S515, S626 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@0; key bytes for MobilePhoneModel@1 |

## S336

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"MobilePhone\", index: 0 }, Column { name: \"MobilePhoneModel\", index: 1 }, Column { name: \"alias1\", index: 2 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q11/default | S001, S002, S154, S155, S308, S337, S457, S486, S610 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@1; key bytes for MobilePhoneModel@2 |

## S337

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"MobilePhone\", index: 0 }, Column { name: \"MobilePhoneModel\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q11/default | S001, S002, S154, S155, S308, S336, S457, S486, S610 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@1; key bytes for MobilePhoneModel@2 |

## S338

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"RegionID\", index: 0 }, Column { name: \"alias1\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q08/default | S004, S005, S157, S158, S339, S459, S488, S599 |  |

## S339

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"RegionID\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q08/default | S004, S005, S157, S158, S338, S459, S488, S599 |  |

## S340

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"RegionID\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "UInt64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "List(Field { data_type: Int64, nullable: true })",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q09/default | S024, S025, S461, S491, S598 | count(DISTINCT hits.UserID)[count distinct]:List(Field { data_type: Int64, nullable: true }); distinct values per group in count(DISTINCT hits.UserID) |

## S341

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"SearchEngineID\", index: 0 }, Column { name: \"ClientIP\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "UInt64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q30/default | S030, S031, S302, S456, S484, S597 | SearchPhrase:Utf8View |

## S342

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"SearchEngineID\", index: 0 }, Column { name: \"SearchPhrase\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q14/default | S057, S058, S300, S457, S486, S595 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |

## S343

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"SearchPhrase\", index: 0 }, Column { name: \"alias1\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q13/default | S012, S013, S163, S164, S322, S344, S474, S515, S626 | SearchPhrase:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1 |

## S345

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"SearchPhrase\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q21/default | S042, S043, S328, S476, S517, S637 | SearchPhrase:Utf8View; URL:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1; min(hits.URL):Utf8View; min(hits.URL)[value]:Utf8View; retained extremum bytes in min(hits.URL) |

## S346

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"SearchPhrase\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "List(Field { data_type: Int64, nullable: true })",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q22/default | S036, S037, S326, S477, S518, S635 | SearchPhrase:Utf8View; Title:Utf8View; URL:Utf8View; count(DISTINCT hits.UserID)[count distinct]:List(Field { data_type: Int64, nullable: true }); distinct values per group in count(DISTINCT hits.UserID); key bytes for SearchPhrase@0; key bytes for SearchPhrase@3; min(hits.Title):Utf8View; min(hits.Title)[value]:Utf8View; min(hits.URL):Utf8View; min(hits.URL)[value]:Utf8View; retained extremum bytes in min(hits.Title); retained extremum bytes in min(hits.URL) |

## S347

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"Title\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q37/default | S081, S082, S329, S474, S515, S636 | Title:Utf8View; key bytes for Title@0 |

## S348

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"TraficSourceID\", index: 0 }, Column { name: \"SearchEngineID\", index: 1 }, Column { name: \"AdvEngineID\", index: 2 }, Column { name: \"CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8(\\\"\\\") END\", index: 3 }, Column { name: \"URL\", index: 4 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q39/default | S051, S052, S327, S454, S482, S632 | CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8("") END:Utf8View; Referer:Utf8View; URL:Utf8View; dst:Utf8View; key bytes for CASE WHEN SearchEngineID@3 = 0 AND AdvEngineID@4 = 0 THEN Referer@1 ELSE  END; key bytes for CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8("") END@3; key bytes for URL@0; key bytes for URL@4; src:Utf8View |

## S349

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"URLHash\", index: 0 }, Column { name: \"EventDate\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q40/default | S066, S067, S315, S463, S492, S629 |  |

## S352

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"UserID\", index: 0 }, Column { name: \"date_part(Utf8(\\\"MINUTE\\\"),to_timestamp_seconds(hits.EventTime))\", index: 1 }, Column { name: \"SearchPhrase\", index: 2 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q18/default | S072, S073, S471, S502, S619 | SearchPhrase:Utf8View; key bytes for SearchPhrase@2 |

## S353

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"UserID\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q15/default | S075, S076, S466, S495, S627 |  |

## S355

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"WindowClientWidth\", index: 0 }, Column { name: \"WindowClientHeight\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q41/default | S054, S055, S299, S455, S483, S628 |  |

## S356

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"alias1\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q04/default | S007, S008, S151, S152, S285, S627 |  |

## S357

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"alias1\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q05/default | S015, S016, S169, S170, S285, S638 | SearchPhrase:Utf8View; alias1:Utf8View; key bytes for SearchPhrase@0; key bytes for alias1@0 |

## S358

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"c_count\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q13/default | S075, S076, S176, S273, S314, S399, S441, S496, S562, S618 | o_comment:Utf8 |

## S359

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"c_custkey\", index: 0 }, Column { name: \"c_name\", index: 1 }, Column { name: \"c_acctbal\", index: 2 }, Column { name: \"c_phone\", index: 3 }, Column { name: \"n_name\", index: 4 }, Column { name: \"c_address\", index: 5 }, Column { name: \"c_comment\", index: 6 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q10/default | S130, S131, S250, S252, S254, S306, S314, S363, S369, S399, S408, S467, S498, S560, S571, S607, S615 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_address@5; key bytes for c_comment@5; key bytes for c_comment@6; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for n_name@8; l_returnflag:Utf8; n_name:Utf8 |

## S360

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"c_custkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/default | S021, S022, S090, S091, S238, S281, S293, S298, S318, S365, S452, S521, S572, S621, S634 | c_phone:Utf8 |

## S361

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"c_custkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/default | S129, S196, S274, S306, S310, S325, S369, S398, S402, S462, S501, S605, S614, S625 | c_mktsegment:Utf8 |

## S362

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"c_nationkey\", index: 3 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 7
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/default | S139, S140, S178, S198, S216, S234, S312, S317, S374, S385, S391, S401, S427, S438, S445, S504, S559, S575, S587, S617, S625 | n_name:Utf8 |

## S363

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"c_nationkey\", index: 3 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q10/default | S130, S131, S250, S252, S254, S306, S314, S359, S369, S399, S408, S467, S498, S560, S571, S607, S615 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_address@5; key bytes for c_comment@5; key bytes for c_comment@6; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for n_name@8; l_returnflag:Utf8; n_name:Utf8 |

## S364

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"c_nationkey\", index: 4 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S365

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"cntrycode\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": true,
      "type": "Utf8",
      "value_byte_bound": 8
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(25, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/default | S021, S022, S090, S091, S238, S281, S293, S298, S318, S360, S452, S521, S572, S621, S634 | c_phone:Utf8 |

## S366

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"date_trunc(Utf8(\\\"minute\\\"),to_timestamp_seconds(hits.EventTime))\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": true,
      "type": "Timestamp(Second, None)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q42/default | S084, S085, S325, S479, S520, S620 |  |

## S367

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_orderkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/default | S136, S137, S182, S200, S230, S232, S274, S325, S388, S389, S397, S416, S433, S446, S505, S567, S571, S574, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |

## S368

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_orderkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S370

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_orderkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/default | S078, S079, S246, S276, S279, S280, S314, S325, S375, S376, S387, S392, S405, S426, S428, S473, S507, S565, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S371

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_orderkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 4
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q12/default | S166, S167, S236, S316, S382, S444, S503, S576, S602 | l_shipmode:Utf8; o_orderpriority:Utf8 |

## S372

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_orderkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(25, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q18/default | S105, S106, S109, S240, S242, S269, S325, S407, S472, S506, S561, S563, S573, S608 | c_name:Utf8; key bytes for c_name@1 |

## S373

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_orderkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q04/default | S078, S079, S270, S321, S325, S404, S409, S447, S508, S603, S604 | key bytes for o_orderpriority@0; o_orderpriority:Utf8 |

## S374

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_orderkey\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/default | S139, S140, S178, S198, S216, S234, S312, S317, S362, S385, S391, S401, S427, S438, S445, S504, S559, S575, S587, S617, S625 | n_name:Utf8 |

## S375

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_orderkey\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/default | S078, S079, S246, S276, S279, S280, S314, S325, S370, S376, S387, S392, S405, S426, S428, S473, S507, S565, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S376

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_orderkey\", index: 2 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/default | S078, S079, S246, S276, S279, S280, S314, S325, S370, S375, S387, S392, S405, S426, S428, S473, S507, S565, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S377

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_partkey\", index: 0 }, Column { name: \"l_suppkey\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(25, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/default | S102, S103, S227, S228, S256, S266, S313, S325, S392, S416, S417, S422, S436, S450, S511, S579, S585, S616, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |

## S378

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_partkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q19/default | S125, S126, S202, S290, S305, S319, S413, S606, S622 | l_shipinstruct:Utf8; l_shipmode:Utf8; p_brand:Utf8; p_container:Utf8 |

## S379

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_partkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q14/default | S119, S120, S206, S289, S306, S577, S605 | p_type:Utf8 |

## S380

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_partkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "UInt64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q17/default | S093, S094, S099, S100, S190, S206, S287, S325, S416, S566, S608, S624 | p_brand:Utf8; p_container:Utf8 |

## S381

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_returnflag\", index: 0 }, Column { name: \"l_linestatus\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Decimal128(25, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(25, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 6)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "UInt64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "UInt64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "UInt64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q01/default | S018, S019, S296, S449, S510, S593 | key bytes for l_linestatus@1; key bytes for l_linestatus@6; key bytes for l_returnflag@0; key bytes for l_returnflag@5; l_linestatus:Utf8; l_returnflag:Utf8 |

## S382

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_shipmode\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 4
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q12/default | S166, S167, S236, S316, S371, S444, S503, S576, S602 | l_shipmode:Utf8; o_orderpriority:Utf8 |

## S383

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_suppkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q15/default | S133, S134, S172, S173, S264, S283, S290, S306, S324, S442, S497, S590, S605 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S384

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_suppkey\", index: 1 }, Column { name: \"c_nationkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S142, S143, S189, S192, S219, S234, S314, S325, S390, S395, S399, S406, S424, S430, S451, S512, S559, S564, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |

## S385

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_suppkey\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/default | S139, S140, S178, S198, S216, S234, S312, S317, S362, S374, S391, S401, S427, S438, S445, S504, S559, S575, S587, S617, S625 | n_name:Utf8 |

## S386

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_suppkey\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S387

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_suppkey\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/default | S078, S079, S246, S276, S279, S280, S314, S325, S370, S375, S376, S392, S405, S426, S428, S473, S507, S565, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S388

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_suppkey\", index: 2 }, Column { name: \"l_partkey\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/default | S136, S137, S182, S200, S230, S232, S274, S325, S367, S389, S397, S416, S433, S446, S505, S567, S571, S574, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |

## S389

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_suppkey\", index: 2 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/default | S136, S137, S182, S200, S230, S232, S274, S325, S367, S388, S397, S416, S433, S446, S505, S567, S571, S574, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |

## S390

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"n_name\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S142, S143, S189, S192, S219, S234, S314, S325, S384, S395, S399, S406, S424, S430, S451, S512, S559, S564, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |

## S391

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"n_nationkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 7
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/default | S139, S140, S178, S198, S216, S234, S312, S317, S362, S374, S385, S401, S427, S438, S445, S504, S559, S575, S587, S617, S625 | n_name:Utf8 |

## S393

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"n_regionkey\", index: 2 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S394

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"n_regionkey\", index: 3 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S400, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S395

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"n_regionkey\", index: 3 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S142, S143, S189, S192, S219, S234, S314, S325, S384, S390, S399, S406, S424, S430, S451, S512, S559, S564, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |

## S396

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"n_regionkey\", index: 9 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S397

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"nation\", index: 0 }, Column { name: \"o_year\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/default | S136, S137, S182, S200, S230, S232, S274, S325, S367, S388, S389, S416, S433, S446, S505, S567, S571, S574, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |

## S398

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"o_custkey\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/default | S129, S196, S274, S306, S310, S325, S361, S369, S402, S462, S501, S605, S614, S625 | c_mktsegment:Utf8 |

## S400

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"o_custkey\", index: 3 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S403, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S401

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"o_custkey\", index: 4 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/default | S139, S140, S178, S198, S216, S234, S312, S317, S362, S374, S385, S391, S427, S438, S445, S504, S559, S575, S587, S617, S625 | n_name:Utf8 |

## S402

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"o_orderkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/default | S129, S196, S274, S306, S310, S325, S361, S369, S398, S462, S501, S605, S614, S625 | c_mktsegment:Utf8 |

## S403

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"o_orderkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S410, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S404

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"o_orderkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q04/default | S078, S079, S270, S321, S325, S373, S409, S447, S508, S603, S604 | key bytes for o_orderpriority@0; o_orderpriority:Utf8 |

## S405

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"o_orderkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/default | S078, S079, S246, S276, S279, S280, S314, S325, S370, S375, S376, S387, S392, S426, S428, S473, S507, S565, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S406

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"o_orderkey\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S142, S143, S189, S192, S219, S234, S314, S325, S384, S390, S395, S399, S424, S430, S451, S512, S559, S564, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |

## S407

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"o_orderkey\", index: 2 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q18/default | S105, S106, S109, S240, S242, S269, S325, S372, S472, S506, S561, S563, S573, S608 | c_name:Utf8; key bytes for c_name@1 |

## S408

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"o_orderkey\", index: 7 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q10/default | S130, S131, S250, S252, S254, S306, S314, S359, S363, S369, S399, S467, S498, S560, S571, S607, S615 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_address@5; key bytes for c_comment@5; key bytes for c_comment@6; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for n_name@8; l_returnflag:Utf8; n_name:Utf8 |

## S409

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"o_orderpriority\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q04/default | S078, S079, S270, S321, S325, S373, S404, S447, S508, S603, S604 | key bytes for o_orderpriority@0; o_orderpriority:Utf8 |

## S410

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"o_year\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S416, S424, S429, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S411

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"p_brand\", index: 0 }, Column { name: \"p_type\", index: 1 }, Column { name: \"p_size\", index: 2 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q16/default | S011, S160, S161, S234, S248, S320, S325, S414, S421, S437, S448, S509, S580, S623, S625 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8; s_comment:Utf8 |

## S412

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"p_partkey\", index: 0 }, Column { name: \"ps_supplycost\", index: 7 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S413

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"p_partkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q19/default | S125, S126, S202, S290, S305, S319, S378, S606, S622 | l_shipinstruct:Utf8; l_shipmode:Utf8; p_brand:Utf8; p_container:Utf8 |

## S414

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"p_partkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q16/default | S011, S160, S161, S234, S248, S320, S325, S411, S421, S437, S448, S509, S580, S623, S625 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8; s_comment:Utf8 |

## S415

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"p_partkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S417

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"ps_partkey\", index: 0 }, Column { name: \"ps_suppkey\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/default | S102, S103, S227, S228, S256, S266, S313, S325, S377, S392, S416, S422, S436, S450, S511, S579, S585, S616, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |

## S418

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"ps_partkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S419

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"ps_partkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(36, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/default | S110, S111, S113, S114, S194, S212, S214, S224, S282, S288, S323, S325, S392, S431, S434, S443, S500, S581, S584, S587, S625 | n_name:Utf8 |

## S420

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"ps_partkey\", index: 1 }, Column { name: \"min(partsupp.ps_supplycost)\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": true,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S421

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"ps_suppkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q16/default | S011, S160, S161, S234, S248, S320, S325, S411, S414, S437, S448, S509, S580, S623, S625 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8; s_comment:Utf8 |

## S422

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"ps_suppkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/default | S102, S103, S227, S228, S256, S266, S313, S325, S377, S392, S416, S417, S436, S450, S511, S579, S585, S616, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |

## S423

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"ps_suppkey\", index: 2 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S425

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"regexp_replace(hits.Referer,Utf8(\\\"^https?://(?:www\\\\.)?([^/]+)/.*$\\\"),Utf8(\\\"\\\\1\\\"))\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "UInt64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q28/default | S039, S040, S329, S330, S480, S522, S638 | Referer:Utf8View; k:Utf8View; key bytes for regexp_replace(Referer@0, ^https?://(?:www\.)?([^/]+)/.*$, \1); key bytes for regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1"))@0; min(hits.Referer):Utf8View; min(hits.Referer)[value]:Utf8View; regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1")):Utf8View; retained extremum bytes in min(hits.Referer) |

## S426

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"s_name\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/default | S078, S079, S246, S276, S279, S280, S314, S325, S370, S375, S376, S387, S392, S405, S428, S473, S507, S565, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S427

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"s_nationkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/default | S139, S140, S178, S198, S216, S234, S312, S317, S362, S374, S385, S391, S401, S438, S445, S504, S559, S575, S587, S617, S625 | n_name:Utf8 |

## S428

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"s_nationkey\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/default | S078, S079, S246, S276, S279, S280, S314, S325, S370, S375, S376, S387, S392, S405, S426, S473, S507, S565, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S429

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"s_nationkey\", index: 2 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S440, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S430

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"s_nationkey\", index: 2 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S142, S143, S189, S192, S219, S234, S314, S325, S384, S390, S395, S399, S406, S424, S451, S512, S559, S564, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |

## S431

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"s_nationkey\", index: 2 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/default | S110, S111, S113, S114, S194, S212, S214, S224, S282, S288, S323, S325, S392, S419, S434, S443, S500, S581, S584, S587, S625 | n_name:Utf8 |

## S432

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"s_nationkey\", index: 2 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S435, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S433

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"s_nationkey\", index: 3 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/default | S136, S137, S182, S200, S230, S232, S274, S325, S367, S388, S389, S397, S416, S446, S505, S567, S571, S574, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |

## S434

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"s_nationkey\", index: 3 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/default | S110, S111, S113, S114, S194, S212, S214, S224, S282, S288, S323, S325, S392, S419, S431, S443, S500, S581, S584, S587, S625 | n_name:Utf8 |

## S435

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"s_nationkey\", index: 4 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S453, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S436

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"s_suppkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/default | S102, S103, S227, S228, S256, S266, S313, S325, S377, S392, S416, S417, S422, S450, S511, S579, S585, S616, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |

## S437

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"s_suppkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q16/default | S011, S160, S161, S234, S248, S320, S325, S411, S414, S421, S448, S509, S580, S623, S625 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8; s_comment:Utf8 |

## S438

```json
{
  "input_partitions": [
    12
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"supp_nation\", index: 0 }, Column { name: \"cust_nation\", index: 1 }, Column { name: \"l_year\", index: 2 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 7
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 7
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/default | S139, S140, S178, S198, S216, S234, S312, S317, S362, S374, S385, S391, S401, S427, S445, S504, S559, S575, S587, S617, S625 | n_name:Utf8 |

## S439

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q07/default | S060, S061, S301, S331, S485, S596 |  |

## S440

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 8)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int32"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S489, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S441

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      },
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q13/default | S075, S076, S176, S273, S314, S358, S399, S496, S562, S618 | o_comment:Utf8 |

## S442

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q15/default | S133, S134, S172, S173, S264, S283, S290, S306, S324, S383, S497, S590, S605 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S443

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(36, 2)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "DESC",
        "nullable": true,
        "nulls": "FIRST",
        "type": "Decimal128(36, 2)"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/default | S110, S111, S113, S114, S194, S212, S214, S224, S282, S288, S323, S325, S392, S419, S431, S434, S500, S581, S584, S587, S625 | n_name:Utf8 |

## S444

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 4
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q12/default | S166, S167, S236, S316, S371, S382, S503, S576, S602 | l_shipmode:Utf8; o_orderpriority:Utf8 |

## S445

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 7
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 7
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int32"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/default | S139, S140, S178, S198, S216, S234, S312, S317, S362, S374, S385, S391, S401, S427, S438, S504, S559, S575, S587, S617, S625 | n_name:Utf8 |

## S446

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int32"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/default | S136, S137, S182, S200, S230, S232, S274, S325, S367, S388, S389, S397, S416, S433, S505, S567, S571, S574, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |

## S447

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q04/default | S078, S079, S270, S321, S325, S373, S404, S409, S508, S603, S604 | key bytes for o_orderpriority@0; o_orderpriority:Utf8 |

## S448

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int32"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q16/default | S011, S160, S161, S234, S248, S320, S325, S411, S414, S421, S437, S509, S580, S623, S625 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8; s_comment:Utf8 |

## S449

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Decimal128(25, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(25, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 6)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(19, 6)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(19, 6)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(19, 6)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q01/default | S018, S019, S296, S381, S510, S593 | key bytes for l_linestatus@1; key bytes for l_linestatus@6; key bytes for l_returnflag@0; key bytes for l_returnflag@5; l_linestatus:Utf8; l_returnflag:Utf8 |

## S450

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/default | S102, S103, S227, S228, S256, S266, S313, S325, S377, S392, S416, S417, S422, S436, S511, S579, S585, S616, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |

## S451

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "DESC",
        "nullable": true,
        "nulls": "FIRST",
        "type": "Decimal128(38, 4)"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S142, S143, S189, S192, S219, S234, S314, S325, S384, S390, S395, S399, S406, S424, S430, S512, S559, S564, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |

## S452

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec",
  "partitions": 12,
  "payload": [
    {
      "nullable": true,
      "type": "Utf8",
      "value_byte_bound": 8
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(25, 2)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": true,
        "nulls": "LAST",
        "type": "Utf8"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/default | S021, S022, S090, S091, S238, S281, S293, S298, S318, S360, S365, S521, S572, S621, S634 | c_phone:Utf8 |

## S453

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "sort": {
    "fetch": 100,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Decimal128(15, 2)"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S481, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S454

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 1010,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q39/default | S051, S052, S327, S348, S482, S632 | CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8("") END:Utf8View; Referer:Utf8View; URL:Utf8View; dst:Utf8View; key bytes for CASE WHEN SearchEngineID@3 = 0 AND AdvEngineID@4 = 0 THEN Referer@1 ELSE  END; key bytes for CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8("") END@3; key bytes for URL@0; key bytes for URL@4; src:Utf8View |

## S455

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10010,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q41/default | S054, S055, S299, S355, S483, S628 |  |

## S456

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q30/default | S030, S031, S302, S341, S484, S597 | SearchPhrase:Utf8View |

## S458

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q35/default | S063, S064, S332, S487, S601 |  |

## S459

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q08/default | S004, S005, S157, S158, S338, S339, S488, S599 |  |

## S460

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 25,
    "keys": [
      {
        "direction": "DESC",
        "nullable": true,
        "nulls": "FIRST",
        "type": "Float64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q27/default | S045, S046, S303, S304, S333, S490, S600 | URL:Utf8View |

## S461

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q09/default | S024, S025, S340, S491, S598 | count(DISTINCT hits.UserID)[count distinct]:List(Field { data_type: Int64, nullable: true }); distinct values per group in count(DISTINCT hits.UserID) |

## S462

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": true,
        "nulls": "FIRST",
        "type": "Decimal128(38, 4)"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Date32"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/default | S129, S196, S274, S306, S310, S325, S361, S369, S398, S402, S501, S605, S614, S625 | c_mktsegment:Utf8 |

## S463

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 110,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q40/default | S066, S067, S315, S349, S492, S629 |  |

## S464

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q23/default | S307, S493, S609 | BrowserCountry:Utf8View; BrowserLanguage:Utf8View; FlashMinor2:Utf8View; FromTag:Utf8View; HitColor:Utf8View; MobilePhoneModel:Utf8View; OpenstatAdID:Utf8View; OpenstatCampaignID:Utf8View; OpenstatServiceName:Utf8View; OpenstatSourceID:Utf8View; OriginalURL:Utf8View; PageCharset:Utf8View; ParamCurrency:Utf8View; ParamOrderID:Utf8View; Params:Utf8View; Referer:Utf8View; SearchPhrase:Utf8View; SocialAction:Utf8View; SocialNetwork:Utf8View; SocialSourcePage:Utf8View; Title:Utf8View; URL:Utf8View; UTMCampaign:Utf8View; UTMContent:Utf8View; UTMMedium:Utf8View; UTMSource:Utf8View; UTMTerm:Utf8View; UserAgentMinor:Utf8View |

## S466

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q15/default | S075, S076, S353, S495, S627 |  |

## S467

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 20,
    "keys": [
      {
        "direction": "DESC",
        "nullable": true,
        "nulls": "FIRST",
        "type": "Decimal128(38, 4)"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q10/default | S130, S131, S250, S252, S254, S306, S314, S359, S363, S369, S399, S408, S498, S560, S571, S607, S615 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_address@5; key bytes for c_comment@5; key bytes for c_comment@6; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for n_name@8; l_returnflag:Utf8; n_name:Utf8 |

## S469

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int64"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8View"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q26/default | S322, S513, S626 | SearchPhrase:Utf8View |

## S470

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q24/default | S322, S514, S626 | SearchPhrase:Utf8View |

## S471

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q18/default | S072, S073, S352, S502, S619 | SearchPhrase:Utf8View; key bytes for SearchPhrase@2 |

## S472

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(25, 2)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 100,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Decimal128(15, 2)"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Date32"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q18/default | S105, S106, S109, S240, S242, S269, S325, S372, S407, S506, S561, S563, S573, S608 | c_name:Utf8; key bytes for c_name@1 |

## S473

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 100,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/default | S078, S079, S246, S276, S279, S280, S314, S325, S370, S375, S376, S387, S392, S405, S426, S428, S507, S565, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S475

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 1010,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q38/default | S081, S082, S329, S350, S516, S630 | URL:Utf8View; key bytes for URL@0 |

## S476

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q21/default | S042, S043, S328, S345, S517, S637 | SearchPhrase:Utf8View; URL:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1; min(hits.URL):Utf8View; min(hits.URL)[value]:Utf8View; retained extremum bytes in min(hits.URL) |

## S477

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q22/default | S036, S037, S326, S346, S518, S635 | SearchPhrase:Utf8View; Title:Utf8View; URL:Utf8View; count(DISTINCT hits.UserID)[count distinct]:List(Field { data_type: Int64, nullable: true }); distinct values per group in count(DISTINCT hits.UserID); key bytes for SearchPhrase@0; key bytes for SearchPhrase@3; min(hits.Title):Utf8View; min(hits.Title)[value]:Utf8View; min(hits.URL):Utf8View; min(hits.URL)[value]:Utf8View; retained extremum bytes in min(hits.Title); retained extremum bytes in min(hits.URL) |

## S478

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8View"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q25/default | S329, S519, S638 | SearchPhrase:Utf8View |

## S479

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": true,
      "type": "Timestamp(Second, None)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 1010,
    "keys": [
      {
        "direction": "ASC",
        "nullable": true,
        "nulls": "LAST",
        "type": "Timestamp(Second, None)"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q42/default | S084, S085, S325, S366, S520, S620 |  |

## S480

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortExec(TopK)",
  "partitions": 12,
  "payload": [
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ],
  "sort": {
    "fetch": 25,
    "keys": [
      {
        "direction": "DESC",
        "nullable": true,
        "nulls": "FIRST",
        "type": "Float64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q28/default | S039, S040, S329, S330, S425, S522, S638 | Referer:Utf8View; k:Utf8View; key bytes for regexp_replace(Referer@0, ^https?://(?:www\.)?([^/]+)/.*$, \1); key bytes for regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1"))@0; min(hits.Referer):Utf8View; min(hits.Referer)[value]:Utf8View; regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1")):Utf8View; retained extremum bytes in min(hits.Referer) |

## S481

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "sort": {
    "fetch": 100,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Decimal128(15, 2)"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S569, S570, S578, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S482

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 1010,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q39/default | S051, S052, S327, S348, S454, S632 | CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8("") END:Utf8View; Referer:Utf8View; URL:Utf8View; dst:Utf8View; key bytes for CASE WHEN SearchEngineID@3 = 0 AND AdvEngineID@4 = 0 THEN Referer@1 ELSE  END; key bytes for CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8("") END@3; key bytes for URL@0; key bytes for URL@4; src:Utf8View |

## S483

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10010,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q41/default | S054, S055, S299, S355, S455, S628 |  |

## S484

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q30/default | S030, S031, S302, S341, S456, S597 | SearchPhrase:Utf8View |

## S485

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q07/default | S060, S061, S301, S331, S439, S596 |  |

## S487

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q35/default | S063, S064, S332, S458, S601 |  |

## S488

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q08/default | S004, S005, S157, S158, S338, S339, S459, S599 |  |

## S489

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 8)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int32"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S559, S568, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S490

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 25,
    "keys": [
      {
        "direction": "DESC",
        "nullable": true,
        "nulls": "FIRST",
        "type": "Float64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q27/default | S045, S046, S303, S304, S333, S460, S600 | URL:Utf8View |

## S491

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q09/default | S024, S025, S340, S461, S598 | count(DISTINCT hits.UserID)[count distinct]:List(Field { data_type: Int64, nullable: true }); distinct values per group in count(DISTINCT hits.UserID) |

## S492

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 110,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q40/default | S066, S067, S315, S349, S463, S629 |  |

## S493

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q23/default | S307, S464, S609 | BrowserCountry:Utf8View; BrowserLanguage:Utf8View; FlashMinor2:Utf8View; FromTag:Utf8View; HitColor:Utf8View; MobilePhoneModel:Utf8View; OpenstatAdID:Utf8View; OpenstatCampaignID:Utf8View; OpenstatServiceName:Utf8View; OpenstatSourceID:Utf8View; OriginalURL:Utf8View; PageCharset:Utf8View; ParamCurrency:Utf8View; ParamOrderID:Utf8View; Params:Utf8View; Referer:Utf8View; SearchPhrase:Utf8View; SocialAction:Utf8View; SocialNetwork:Utf8View; SocialSourcePage:Utf8View; Title:Utf8View; URL:Utf8View; UTMCampaign:Utf8View; UTMContent:Utf8View; UTMMedium:Utf8View; UTMSource:Utf8View; UTMTerm:Utf8View; UserAgentMinor:Utf8View |

## S495

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q15/default | S075, S076, S353, S466, S627 |  |

## S496

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      },
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q13/default | S075, S076, S176, S273, S314, S358, S399, S441, S562, S618 | o_comment:Utf8 |

## S497

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q15/default | S133, S134, S172, S173, S264, S283, S290, S306, S324, S383, S442, S590, S605 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S498

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "sort": {
    "fetch": 20,
    "keys": [
      {
        "direction": "DESC",
        "nullable": true,
        "nulls": "FIRST",
        "type": "Decimal128(38, 4)"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q10/default | S130, S131, S250, S252, S254, S306, S314, S359, S363, S369, S399, S408, S467, S560, S571, S607, S615 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_address@5; key bytes for c_comment@5; key bytes for c_comment@6; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for n_name@8; l_returnflag:Utf8; n_name:Utf8 |

## S500

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(36, 2)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "DESC",
        "nullable": true,
        "nulls": "FIRST",
        "type": "Decimal128(36, 2)"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/default | S110, S111, S113, S114, S194, S212, S214, S224, S282, S288, S323, S325, S392, S419, S431, S434, S443, S581, S584, S587, S625 | n_name:Utf8 |

## S501

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": true,
        "nulls": "FIRST",
        "type": "Decimal128(38, 4)"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Date32"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/default | S129, S196, S274, S306, S310, S325, S361, S369, S398, S402, S462, S605, S614, S625 | c_mktsegment:Utf8 |

## S502

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q18/default | S072, S073, S352, S471, S619 | SearchPhrase:Utf8View; key bytes for SearchPhrase@2 |

## S503

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 4
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q12/default | S166, S167, S236, S316, S371, S382, S444, S576, S602 | l_shipmode:Utf8; o_orderpriority:Utf8 |

## S504

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 7
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 7
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int32"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/default | S139, S140, S178, S198, S216, S234, S312, S317, S362, S374, S385, S391, S401, S427, S438, S445, S559, S575, S587, S617, S625 | n_name:Utf8 |

## S505

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int32"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/default | S136, S137, S182, S200, S230, S232, S274, S325, S367, S388, S389, S397, S416, S433, S446, S567, S571, S574, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |

## S506

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(25, 2)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 100,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Decimal128(15, 2)"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Date32"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q18/default | S105, S106, S109, S240, S242, S269, S325, S372, S407, S472, S561, S563, S573, S608 | c_name:Utf8; key bytes for c_name@1 |

## S507

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 100,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/default | S078, S079, S246, S276, S279, S280, S314, S325, S370, S375, S376, S387, S392, S405, S426, S428, S473, S565, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S508

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q04/default | S078, S079, S270, S321, S325, S373, S404, S409, S447, S603, S604 | key bytes for o_orderpriority@0; o_orderpriority:Utf8 |

## S509

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int32"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q16/default | S011, S160, S161, S234, S248, S320, S325, S411, S414, S421, S437, S448, S580, S623, S625 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8; s_comment:Utf8 |

## S510

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Decimal128(25, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(25, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 6)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(19, 6)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(19, 6)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(19, 6)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q01/default | S018, S019, S296, S381, S449, S593 | key bytes for l_linestatus@1; key bytes for l_linestatus@6; key bytes for l_returnflag@0; key bytes for l_returnflag@5; l_linestatus:Utf8; l_returnflag:Utf8 |

## S511

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/default | S102, S103, S227, S228, S256, S266, S313, S325, S377, S392, S416, S417, S422, S436, S450, S579, S585, S616, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |

## S512

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "DESC",
        "nullable": true,
        "nulls": "FIRST",
        "type": "Decimal128(38, 4)"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S142, S143, S189, S192, S219, S234, S314, S325, S384, S390, S395, S399, S406, S424, S430, S451, S559, S564, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |

## S513

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int64"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8View"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q26/default | S322, S469, S626 | SearchPhrase:Utf8View |

## S514

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q24/default | S322, S470, S626 | SearchPhrase:Utf8View |

## S516

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 1010,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q38/default | S081, S082, S329, S350, S475, S630 | URL:Utf8View; key bytes for URL@0 |

## S517

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q21/default | S042, S043, S328, S345, S476, S637 | SearchPhrase:Utf8View; URL:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1; min(hits.URL):Utf8View; min(hits.URL)[value]:Utf8View; retained extremum bytes in min(hits.URL) |

## S518

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q22/default | S036, S037, S326, S346, S477, S635 | SearchPhrase:Utf8View; Title:Utf8View; URL:Utf8View; count(DISTINCT hits.UserID)[count distinct]:List(Field { data_type: Int64, nullable: true }); distinct values per group in count(DISTINCT hits.UserID); key bytes for SearchPhrase@0; key bytes for SearchPhrase@3; min(hits.Title):Utf8View; min(hits.Title)[value]:Utf8View; min(hits.URL):Utf8View; min(hits.URL)[value]:Utf8View; retained extremum bytes in min(hits.Title); retained extremum bytes in min(hits.URL) |

## S519

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8View"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q25/default | S329, S478, S638 | SearchPhrase:Utf8View |

## S520

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": true,
      "type": "Timestamp(Second, None)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 1010,
    "keys": [
      {
        "direction": "ASC",
        "nullable": true,
        "nulls": "LAST",
        "type": "Timestamp(Second, None)"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q42/default | S084, S085, S325, S366, S479, S620 |  |

## S521

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": true,
      "type": "Utf8",
      "value_byte_bound": 8
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(25, 2)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": true,
        "nulls": "LAST",
        "type": "Utf8"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/default | S021, S022, S090, S091, S238, S281, S293, S298, S318, S360, S365, S452, S572, S621, S634 | c_phone:Utf8 |

## S522

```json
{
  "input_partitions": [
    12
  ],
  "operator": "SortPreservingMergeExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ],
  "sort": {
    "fetch": 25,
    "keys": [
      {
        "direction": "DESC",
        "nullable": true,
        "nulls": "FIRST",
        "type": "Float64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q28/default | S039, S040, S329, S330, S425, S480, S638 | Referer:Utf8View; k:Utf8View; key bytes for regexp_replace(Referer@0, ^https?://(?:www\.)?([^/]+)/.*$, \1); key bytes for regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1"))@0; min(hits.Referer):Utf8View; min(hits.Referer)[value]:Utf8View; regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1")):Utf8View; retained extremum bytes in min(hits.Referer) |

## S524

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q01/one | S020, S649 | key bytes for l_linestatus@6; key bytes for l_returnflag@5; l_linestatus:Utf8; l_returnflag:Utf8 |

## S525

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q06/one | S118 |  |

## S526

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/one | S023, S092, S237, S281, S546, S652 | c_phone:Utf8 |

## S527

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q41/one | S056, S655 |  |

## S528

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q14/one | S059, S657 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |

## S529

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q07/one | S062, S639 |  |

## S530

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q30/one | S032, S656 |  |

## S531

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q27/one | S047, S532, S660 | URL:Utf8View |

## S532

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q27/one | S047, S531, S660 | URL:Utf8View |

## S533

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q19/one | S127, S201, S547 | p_brand:Utf8; p_container:Utf8 |

## S535

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "UInt16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q23/one | S664 | BrowserCountry:Utf8View; BrowserLanguage:Utf8View; FlashMinor2:Utf8View; FromTag:Utf8View; HitColor:Utf8View; MobilePhoneModel:Utf8View; OpenstatAdID:Utf8View; OpenstatCampaignID:Utf8View; OpenstatServiceName:Utf8View; OpenstatSourceID:Utf8View; OriginalURL:Utf8View; PageCharset:Utf8View; ParamCurrency:Utf8View; ParamOrderID:Utf8View; Params:Utf8View; Referer:Utf8View; SearchPhrase:Utf8View; SocialAction:Utf8View; SocialNetwork:Utf8View; SocialSourcePage:Utf8View; Title:Utf8View; URL:Utf8View; UTMCampaign:Utf8View; UTMContent:Utf8View; UTMMedium:Utf8View; UTMSource:Utf8View; UTMTerm:Utf8View; UserAgentMinor:Utf8View |

## S536

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q11/one | S003, S156, S657 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@1; key bytes for MobilePhoneModel@2 |

## S537

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q31/one | S035, S665 |  |

## S538

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/one | S128, S195, S272, S534, S553, S662 |  |

## S539

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/one | S124, S179, S183, S185, S203, S218, S272, S553, S640 | n_name:Utf8 |

## S540

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/one | S141, S177, S197, S215, S233, S545, S645 |  |

## S541

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/one | S104, S225, S226, S255, S265, S553, S650 | s_address:Utf8; s_name:Utf8 |

## S543

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "UInt16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q40/one | S068, S663 |  |

## S544

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 4
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q12/one | S168, S235, S644 |  |

## S545

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 7
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/one | S141, S177, S197, S215, S233, S540, S645 |  |

## S546

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/one | S023, S092, S237, S281, S526, S652 | c_phone:Utf8 |

## S547

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q19/one | S127, S201, S533 | p_brand:Utf8; p_container:Utf8 |

## S548

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q16/one | S010, S162, S233, S247, S553, S648 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8 |

## S551

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(36, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/one | S112, S115, S193, S211, S213, S223, S282, S553, S643 |  |

## S552

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q15/one | S135, S174, S263, S283, S534, S642 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S554

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q22/one | S038, S677 | SearchPhrase:Utf8View; Title:Utf8View; URL:Utf8View; distinct values per group in count(DISTINCT hits.UserID); key bytes for SearchPhrase@3; min(hits.Title):Utf8View; min(hits.URL):Utf8View; retained extremum bytes in min(hits.Title); retained extremum bytes in min(hits.URL) |

## S555

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q39/one | S053, S654 | CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8("") END:Utf8View; Referer:Utf8View; URL:Utf8View; key bytes for CASE WHEN SearchEngineID@3 = 0 AND AdvEngineID@4 = 0 THEN Referer@1 ELSE  END; key bytes for URL@0 |

## S556

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q21/one | S044, S676 | SearchPhrase:Utf8View; URL:Utf8View; key bytes for SearchPhrase@1; min(hits.URL):Utf8View; retained extremum bytes in min(hits.URL) |

## S558

```json
{
  "input_partitions": [
    1
  ],
  "operator": "FilterExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q28/one | S041, S557, S680 | Referer:Utf8View; key bytes for regexp_replace(Referer@0, ^https?://(?:www\.)?([^/]+)/.*$, \1); min(hits.Referer):Utf8View; regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1")):Utf8View; retained extremum bytes in min(hits.Referer) |

## S560

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"c_custkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q10/default | S130, S131, S250, S252, S254, S306, S314, S359, S363, S369, S399, S408, S467, S498, S571, S607, S615 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_address@5; key bytes for c_comment@5; key bytes for c_comment@6; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for n_name@8; l_returnflag:Utf8; n_name:Utf8 |

## S561

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"c_custkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q18/default | S105, S106, S109, S240, S242, S269, S325, S372, S407, S472, S506, S563, S573, S608 | c_name:Utf8; key bytes for c_name@1 |

## S562

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"c_custkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q13/default | S075, S076, S176, S273, S314, S358, S399, S441, S496, S618 | o_comment:Utf8 |

## S563

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_orderkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q18/default | S105, S106, S109, S240, S242, S269, S325, S372, S407, S472, S506, S561, S573, S608 | c_name:Utf8; key bytes for c_name@1 |

## S564

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_orderkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S142, S143, S189, S192, S219, S234, S314, S325, S384, S390, S395, S399, S406, S424, S430, S451, S512, S559, S570, S586, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |

## S565

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_orderkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/default | S078, S079, S246, S276, S279, S280, S314, S325, S370, S375, S376, S387, S392, S405, S426, S428, S473, S507, S588, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S566

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_partkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q17/default | S093, S094, S099, S100, S190, S206, S287, S325, S380, S416, S608, S624 | p_brand:Utf8; p_container:Utf8 |

## S567

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_partkey\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/default | S136, S137, S182, S200, S230, S232, S274, S325, S367, S388, S389, S397, S416, S433, S446, S505, S571, S574, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |

## S568

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"l_partkey\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/default | S122, S123, S180, S184, S186, S204, S220, S274, S311, S325, S364, S368, S386, S394, S400, S403, S410, S416, S424, S429, S440, S489, S559, S569, S571, S587, S615, S625 | n_name:Utf8; p_type:Utf8; r_name:Utf8 |

## S572

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"o_custkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/default | S021, S022, S090, S091, S238, S281, S293, S298, S318, S360, S365, S452, S521, S621, S634 | c_phone:Utf8 |

## S573

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"o_custkey\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q18/default | S105, S106, S109, S240, S242, S269, S325, S372, S407, S472, S506, S561, S563, S608 | c_name:Utf8; key bytes for c_name@1 |

## S574

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"o_orderkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/default | S136, S137, S182, S200, S230, S232, S274, S325, S367, S388, S389, S397, S416, S433, S446, S505, S567, S571, S582, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |

## S575

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"o_orderkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/default | S139, S140, S178, S198, S216, S234, S312, S317, S362, S374, S385, S391, S401, S427, S438, S445, S504, S559, S587, S617, S625 | n_name:Utf8 |

## S576

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"o_orderkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q12/default | S166, S167, S236, S316, S371, S382, S444, S503, S602 | l_shipmode:Utf8; o_orderpriority:Utf8 |

## S577

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"p_partkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q14/default | S119, S120, S206, S289, S306, S379, S605 | p_type:Utf8 |

## S578

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"ps_partkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S583, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S579

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"ps_partkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/default | S102, S103, S227, S228, S256, S266, S313, S325, S377, S392, S416, S417, S422, S436, S450, S511, S585, S616, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |

## S580

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"ps_partkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q16/default | S011, S160, S161, S234, S248, S320, S325, S411, S414, S421, S437, S448, S509, S623, S625 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8; s_comment:Utf8 |

## S581

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"ps_suppkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/default | S110, S111, S113, S114, S194, S212, S214, S224, S282, S288, S323, S325, S392, S419, S431, S434, S443, S500, S584, S587, S625 | n_name:Utf8 |

## S582

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"ps_suppkey\", index: 1 }, Column { name: \"ps_partkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/default | S136, S137, S182, S200, S230, S232, S274, S325, S367, S388, S389, S397, S416, S433, S446, S505, S567, S571, S574, S587, S625 | key bytes for nation@0; n_name:Utf8; nation:Utf8; p_name:Utf8 |

## S583

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"ps_suppkey\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S587, S589, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S584

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"ps_suppkey\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/default | S110, S111, S113, S114, S194, S212, S214, S224, S282, S288, S323, S325, S392, S419, S431, S434, S443, S500, S581, S587, S625 | n_name:Utf8 |

## S585

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"s_nationkey\", index: 3 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/default | S102, S103, S227, S228, S256, S266, S313, S325, S377, S392, S416, S417, S422, S436, S450, S511, S579, S616, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |

## S586

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"s_suppkey\", index: 0 }, Column { name: \"s_nationkey\", index: 1 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/default | S142, S143, S189, S192, S219, S234, S314, S325, S384, S390, S395, S399, S406, S424, S430, S451, S512, S559, S564, S570, S615, S625 | key bytes for n_name@0; key bytes for n_name@2; n_name:Utf8; r_name:Utf8 |

## S588

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"s_suppkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/default | S078, S079, S246, S276, S279, S280, S314, S325, S370, S375, S376, S387, S392, S405, S426, S428, S473, S507, S565, S613, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S589

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"s_suppkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/default | S096, S097, S209, S210, S222, S244, S258, S260, S262, S269, S321, S325, S393, S396, S412, S415, S418, S420, S423, S424, S432, S435, S453, S481, S569, S570, S578, S583, S587, S623, S625 | n_name:Utf8; p_mfgr:Utf8; p_type:Utf8; r_name:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S590

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "Hash([Column { name: \"s_suppkey\", index: 0 }], 12)",
  "partitioning": "Hash",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q15/default | S133, S134, S172, S173, S264, S283, S290, S306, S324, S383, S442, S497, S605 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S591

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": []
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q00/default | S048, S049, S285 |  |

## S592

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q06/default | S116, S117, S290, S297 |  |

## S593

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q01/default | S018, S019, S296, S381, S449, S510 | key bytes for l_linestatus@1; key bytes for l_linestatus@6; key bytes for l_returnflag@0; key bytes for l_returnflag@5; l_linestatus:Utf8; l_returnflag:Utf8 |

## S594

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q02/default | S027, S028, S291 |  |

## S595

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q14/default | S057, S058, S300, S342, S457, S486 | SearchPhrase:Utf8View; key bytes for SearchPhrase@1 |

## S597

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q30/default | S030, S031, S302, S341, S456, S484 | SearchPhrase:Utf8View |

## S598

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q09/default | S024, S025, S340, S461, S491 | count(DISTINCT hits.UserID)[count distinct]:List(Field { data_type: Int64, nullable: true }); distinct values per group in count(DISTINCT hits.UserID) |

## S599

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q08/default | S004, S005, S157, S158, S338, S339, S459, S488 |  |

## S600

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q27/default | S045, S046, S303, S304, S333, S460, S490 | URL:Utf8View |

## S601

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q35/default | S063, S064, S332, S458, S487 |  |

## S602

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q12/default | S166, S167, S236, S316, S371, S382, S444, S503, S576 | l_shipmode:Utf8; o_orderpriority:Utf8 |

## S603

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q04/default | S078, S079, S270, S321, S325, S373, S404, S409, S447, S508, S604 | key bytes for o_orderpriority@0; o_orderpriority:Utf8 |

## S604

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q04/default | S078, S079, S270, S321, S325, S373, S404, S409, S447, S508, S603 | key bytes for o_orderpriority@0; o_orderpriority:Utf8 |

## S606

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q19/default | S125, S126, S202, S290, S305, S319, S378, S413, S622 | l_shipinstruct:Utf8; l_shipmode:Utf8; p_brand:Utf8; p_container:Utf8 |

## S607

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q10/default | S130, S131, S250, S252, S254, S306, S314, S359, S363, S369, S399, S408, S467, S498, S560, S571, S615 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_address@5; key bytes for c_comment@5; key bytes for c_comment@6; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for n_name@8; l_returnflag:Utf8; n_name:Utf8 |

## S609

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "UInt16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q23/default | S307, S464, S493 | BrowserCountry:Utf8View; BrowserLanguage:Utf8View; FlashMinor2:Utf8View; FromTag:Utf8View; HitColor:Utf8View; MobilePhoneModel:Utf8View; OpenstatAdID:Utf8View; OpenstatCampaignID:Utf8View; OpenstatServiceName:Utf8View; OpenstatSourceID:Utf8View; OriginalURL:Utf8View; PageCharset:Utf8View; ParamCurrency:Utf8View; ParamOrderID:Utf8View; Params:Utf8View; Referer:Utf8View; SearchPhrase:Utf8View; SocialAction:Utf8View; SocialNetwork:Utf8View; SocialSourcePage:Utf8View; Title:Utf8View; URL:Utf8View; UTMCampaign:Utf8View; UTMContent:Utf8View; UTMMedium:Utf8View; UTMSource:Utf8View; UTMTerm:Utf8View; UserAgentMinor:Utf8View |

## S610

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q11/default | S001, S002, S154, S155, S308, S336, S337, S457, S486 | MobilePhoneModel:Utf8View; key bytes for MobilePhoneModel@1; key bytes for MobilePhoneModel@2 |

## S611

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q31/default | S033, S034, S309, S354, S465, S494 | SearchPhrase:Utf8View |

## S612

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q32/default | S033, S034, S354, S465, S494 |  |

## S613

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/default | S078, S079, S246, S276, S279, S280, S314, S325, S370, S375, S376, S387, S392, S405, S426, S428, S473, S507, S565, S588, S625 | key bytes for s_name@0; n_name:Utf8; o_orderstatus:Utf8; s_name:Utf8 |

## S614

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/default | S129, S196, S274, S306, S310, S325, S361, S369, S398, S402, S462, S501, S605, S625 | c_mktsegment:Utf8 |

## S616

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/default | S102, S103, S227, S228, S256, S266, S313, S325, S377, S392, S416, S417, S422, S436, S450, S511, S579, S585, S625 | n_name:Utf8; p_name:Utf8; s_address:Utf8; s_name:Utf8 |

## S617

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/default | S139, S140, S178, S198, S216, S234, S312, S317, S362, S374, S385, S391, S401, S427, S438, S445, S504, S559, S575, S587, S625 | n_name:Utf8 |

## S618

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q13/default | S075, S076, S176, S273, S314, S358, S399, S441, S496, S562 | o_comment:Utf8 |

## S619

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q18/default | S072, S073, S352, S471, S502 | SearchPhrase:Utf8View; key bytes for SearchPhrase@2 |

## S620

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "UInt16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q42/default | S084, S085, S325, S366, S479, S520 |  |

## S621

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/default | S021, S022, S090, S091, S238, S281, S293, S298, S318, S360, S365, S452, S521, S572, S634 | c_phone:Utf8 |

## S622

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q19/default | S125, S126, S202, S290, S305, S319, S378, S413, S606 | l_shipinstruct:Utf8; l_shipmode:Utf8; p_brand:Utf8; p_container:Utf8 |

## S624

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q17/default | S093, S094, S099, S100, S190, S206, S287, S325, S380, S416, S566, S608 | p_brand:Utf8; p_container:Utf8 |

## S628

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "UInt16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q41/default | S054, S055, S299, S355, S455, S483 |  |

## S629

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "UInt16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q40/default | S066, S067, S315, S349, S463, S492 |  |

## S630

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "UInt16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q38/default | S081, S082, S329, S350, S475, S516 | URL:Utf8View; key bytes for URL@0 |

## S631

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "UInt16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q36/default | S081, S082, S329, S350, S474, S515 | URL:Utf8View; key bytes for URL@0 |

## S632

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "UInt16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q39/default | S051, S052, S327, S348, S454, S482 | CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8("") END:Utf8View; Referer:Utf8View; URL:Utf8View; dst:Utf8View; key bytes for CASE WHEN SearchEngineID@3 = 0 AND AdvEngineID@4 = 0 THEN Referer@1 ELSE  END; key bytes for CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8("") END@3; key bytes for URL@0; key bytes for URL@4; src:Utf8View |

## S633

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "UInt16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q06/default | S087, S088, S286 |  |

## S634

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/default | S021, S022, S090, S091, S238, S281, S293, S298, S318, S360, S365, S452, S521, S572, S621 | c_phone:Utf8 |

## S635

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q22/default | S036, S037, S326, S346, S477, S518 | SearchPhrase:Utf8View; Title:Utf8View; URL:Utf8View; count(DISTINCT hits.UserID)[count distinct]:List(Field { data_type: Int64, nullable: true }); distinct values per group in count(DISTINCT hits.UserID); key bytes for SearchPhrase@0; key bytes for SearchPhrase@3; min(hits.Title):Utf8View; min(hits.Title)[value]:Utf8View; min(hits.URL):Utf8View; min(hits.URL)[value]:Utf8View; retained extremum bytes in min(hits.Title); retained extremum bytes in min(hits.URL) |

## S636

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "UInt16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q37/default | S081, S082, S329, S347, S474, S515 | Title:Utf8View; key bytes for Title@0 |

## S637

```json
{
  "input_partitions": [
    1
  ],
  "operator": "RepartitionExec",
  "partition_expressions": "RoundRobinBatch(12)",
  "partitioning": "RoundRobin",
  "partitions": 12,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ]
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q21/default | S042, S043, S328, S345, S476, S517 | SearchPhrase:Utf8View; URL:Utf8View; key bytes for SearchPhrase@0; key bytes for SearchPhrase@1; min(hits.URL):Utf8View; min(hits.URL)[value]:Utf8View; retained extremum bytes in min(hits.URL) |

## S639

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q07/one | S062, S529 |  |

## S640

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 8)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int32"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q08/one | S124, S179, S183, S185, S203, S218, S272, S539, S553 | n_name:Utf8 |

## S641

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      },
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q13/one | S077, S175, S271, S542 |  |

## S642

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q15/one | S135, S174, S263, S283, S534, S552 | s_address:Utf8; s_name:Utf8; s_phone:Utf8 |

## S643

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(36, 2)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "DESC",
        "nullable": true,
        "nulls": "FIRST",
        "type": "Decimal128(36, 2)"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q11/one | S112, S115, S193, S211, S213, S223, S282, S551, S553 |  |

## S644

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 4
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q12/one | S168, S235, S544 |  |

## S645

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 7
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": 7
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int32"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q07/one | S141, S177, S197, S215, S233, S540, S545 |  |

## S646

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int32"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q09/one | S138, S181, S199, S229, S231, S272, S553 | key bytes for nation@0; nation:Utf8 |

## S647

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q04/one | S080, S268, S549, S553 | key bytes for o_orderpriority@0; o_orderpriority:Utf8 |

## S648

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int32"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q16/one | S010, S162, S233, S247, S548, S553 | key bytes for p_brand@0; key bytes for p_brand@1; key bytes for p_type@1; key bytes for p_type@2; p_brand:Utf8; p_type:Utf8 |

## S649

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Decimal128(25, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(25, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 6)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(19, 6)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(19, 6)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(19, 6)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q01/one | S020, S524 | key bytes for l_linestatus@6; key bytes for l_returnflag@5; l_linestatus:Utf8; l_returnflag:Utf8 |

## S650

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q20/one | S104, S225, S226, S255, S265, S541, S553 | s_address:Utf8; s_name:Utf8 |

## S651

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "DESC",
        "nullable": true,
        "nulls": "FIRST",
        "type": "Decimal128(38, 4)"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q05/one | S144, S187, S191, S217, S233, S542, S553 | key bytes for n_name@2; n_name:Utf8 |

## S652

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec",
  "partitions": 1,
  "payload": [
    {
      "nullable": true,
      "type": "Utf8",
      "value_byte_bound": 8
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(25, 2)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": null,
    "keys": [
      {
        "direction": "ASC",
        "nullable": true,
        "nulls": "LAST",
        "type": "Utf8"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q22/one | S023, S092, S237, S281, S526, S546 | c_phone:Utf8 |

## S653

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    }
  ],
  "sort": {
    "fetch": 100,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Decimal128(15, 2)"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q02/one | S098, S207, S208, S221, S243, S257, S259, S261, S267, S549, S553 | n_name:Utf8; p_mfgr:Utf8; s_address:Utf8; s_comment:Utf8; s_name:Utf8; s_phone:Utf8 |

## S654

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 1010,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q39/one | S053, S555 | CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8("") END:Utf8View; Referer:Utf8View; URL:Utf8View; key bytes for CASE WHEN SearchEngineID@3 = 0 AND AdvEngineID@4 = 0 THEN Referer@1 ELSE  END; key bytes for URL@0 |

## S655

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10010,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q41/one | S056, S527 |  |

## S656

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q30/one | S032, S530 |  |

## S658

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q35/one | S065 |  |

## S659

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q08/one | S006, S159 |  |

## S660

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 25,
    "keys": [
      {
        "direction": "DESC",
        "nullable": true,
        "nulls": "FIRST",
        "type": "Float64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q27/one | S047, S531, S532 | URL:Utf8View |

## S661

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q09/one | S026 | distinct values per group in count(DISTINCT hits.UserID) |

## S662

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": true,
        "nulls": "FIRST",
        "type": "Decimal128(38, 4)"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Date32"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q03/one | S128, S195, S272, S534, S538, S553 |  |

## S663

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 110,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q40/one | S068, S543 |  |

## S664

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int16",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q23/one | S535 | BrowserCountry:Utf8View; BrowserLanguage:Utf8View; FlashMinor2:Utf8View; FromTag:Utf8View; HitColor:Utf8View; MobilePhoneModel:Utf8View; OpenstatAdID:Utf8View; OpenstatCampaignID:Utf8View; OpenstatServiceName:Utf8View; OpenstatSourceID:Utf8View; OriginalURL:Utf8View; PageCharset:Utf8View; ParamCurrency:Utf8View; ParamOrderID:Utf8View; Params:Utf8View; Referer:Utf8View; SearchPhrase:Utf8View; SocialAction:Utf8View; SocialNetwork:Utf8View; SocialSourcePage:Utf8View; Title:Utf8View; URL:Utf8View; UTMCampaign:Utf8View; UTMContent:Utf8View; UTMMedium:Utf8View; UTMSource:Utf8View; UTMTerm:Utf8View; UserAgentMinor:Utf8View |

## S666

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q15/one | S077 |  |

## S667

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Decimal128(38, 4)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 20,
    "keys": [
      {
        "direction": "DESC",
        "nullable": true,
        "nulls": "FIRST",
        "type": "Decimal128(38, 4)"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q10/one | S132, S249, S251, S253, S534, S542 | c_address:Utf8; c_comment:Utf8; c_name:Utf8; c_phone:Utf8; key bytes for c_address@2; key bytes for c_comment@5; key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@8; n_name:Utf8 |

## S669

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int64"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8View"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q26/one | S550 | SearchPhrase:Utf8View |

## S670

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q24/one | S550 | SearchPhrase:Utf8View |

## S671

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Int32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q18/one | S074 | SearchPhrase:Utf8View; key bytes for SearchPhrase@2 |

## S672

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Date32",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Decimal128(15, 2)",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Decimal128(25, 2)",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 100,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Decimal128(15, 2)"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Date32"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q18/one | S107, S108, S239, S241, S267, S553 | c_name:Utf8; key bytes for c_name@1 |

## S673

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 100,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      },
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| derived-from-tpch-q21/one | S080, S245, S275, S277, S278, S542, S553 | key bytes for s_name@0; s_name:Utf8 |

## S675

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 1010,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q38/one | S083, S557 | URL:Utf8View; key bytes for URL@0 |

## S676

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q21/one | S044, S556 | SearchPhrase:Utf8View; URL:Utf8View; key bytes for SearchPhrase@1; min(hits.URL):Utf8View; retained extremum bytes in min(hits.URL) |

## S677

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "DESC",
        "nullable": false,
        "nulls": "FIRST",
        "type": "Int64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q22/one | S038, S554 | SearchPhrase:Utf8View; Title:Utf8View; URL:Utf8View; distinct values per group in count(DISTINCT hits.UserID); key bytes for SearchPhrase@3; min(hits.Title):Utf8View; min(hits.URL):Utf8View; retained extremum bytes in min(hits.Title); retained extremum bytes in min(hits.URL) |

## S678

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": false,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ],
  "sort": {
    "fetch": 10,
    "keys": [
      {
        "direction": "ASC",
        "nullable": false,
        "nulls": "LAST",
        "type": "Utf8View"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q25/one | S557 | SearchPhrase:Utf8View |

## S679

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": true,
      "type": "Timestamp(Second, None)",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    }
  ],
  "sort": {
    "fetch": 1010,
    "keys": [
      {
        "direction": "ASC",
        "nullable": true,
        "nulls": "LAST",
        "type": "Timestamp(Second, None)"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q42/one | S086, S553 |  |

## S680

```json
{
  "input_partitions": [
    1
  ],
  "operator": "SortExec(TopK)",
  "partitions": 1,
  "payload": [
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    },
    {
      "nullable": true,
      "type": "Float64",
      "value_byte_bound": 0
    },
    {
      "nullable": false,
      "type": "Int64",
      "value_byte_bound": 0
    },
    {
      "nullable": true,
      "type": "Utf8View",
      "value_byte_bound": null
    }
  ],
  "sort": {
    "fetch": 25,
    "keys": [
      {
        "direction": "DESC",
        "nullable": true,
        "nulls": "FIRST",
        "type": "Float64"
      }
    ]
  }
}
```

Immediate gain: 0.

| Query/setting | Other sheets still needed | Other bounds still needed |
|---|---|---|
| clickbench-q28/one | S041, S557, S558 | Referer:Utf8View; key bytes for regexp_replace(Referer@0, ^https?://(?:www\.)?([^/]+)/.*$, \1); min(hits.Referer):Utf8View; regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1")):Utf8View; retained extremum bytes in min(hits.Referer) |
