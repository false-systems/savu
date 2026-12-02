use std::fmt;
use std::ops::Range;
use std::sync::Mutex;

use async_trait::async_trait;
use bytes::Bytes;
use datafusion::object_store::{
    CopyOptions, GetOptions, GetResult, ListResult, MultipartUpload, ObjectMeta, ObjectStore,
    PutMultipartOptions, PutOptions, PutPayload, PutResult, Result, local::LocalFileSystem,
    path::Path,
};
use futures::stream::BoxStream;
use serde_json::{Value, json};

#[derive(Debug, Default)]
struct Reads {
    ranges: [(u64, u64, usize); 16],
    len: usize,
    unobserved_gets: usize,
    invalid: bool,
}

#[derive(Debug, Default)]
pub struct ObservedLocalStore {
    inner: LocalFileSystem,
    reads: Mutex<Reads>,
}

impl ObservedLocalStore {
    pub fn reading(&self) -> Value {
        let reads = self.reads.lock().unwrap();
        json!({
            "kind": "object_store_reads",
            "ranges": reads.ranges[..reads.len],
            "unobserved_gets": reads.unobserved_gets,
            "invalid": reads.invalid,
        })
    }
}

impl fmt::Display for ObservedLocalStore {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "observed({})", self.inner)
    }
}

#[async_trait]
impl ObjectStore for ObservedLocalStore {
    async fn get_opts(&self, location: &Path, options: GetOptions) -> Result<GetResult> {
        if !options.head {
            self.reads.lock().unwrap().unobserved_gets += 1;
        }
        self.inner.get_opts(location, options).await
    }

    async fn get_ranges(&self, location: &Path, ranges: &[Range<u64>]) -> Result<Vec<Bytes>> {
        let buffers = self.inner.get_ranges(location, ranges).await?;
        let mut reads = self.reads.lock().unwrap();
        reads.invalid |= ranges.len() != buffers.len();
        for (range, buffer) in ranges.iter().zip(&buffers) {
            let index = reads.len;
            if index == reads.ranges.len() {
                reads.invalid = true;
                break;
            }
            reads.ranges[index] = (range.start, range.end, buffer.len());
            reads.len += 1;
        }
        Ok(buffers)
    }

    fn list(&self, prefix: Option<&Path>) -> BoxStream<'static, Result<ObjectMeta>> {
        self.inner.list(prefix)
    }

    async fn list_with_delimiter(&self, prefix: Option<&Path>) -> Result<ListResult> {
        self.inner.list_with_delimiter(prefix).await
    }

    async fn put_opts(
        &self,
        location: &Path,
        data: PutPayload,
        options: PutOptions,
    ) -> Result<PutResult> {
        self.inner.put_opts(location, data, options).await
    }

    async fn put_multipart_opts(
        &self,
        location: &Path,
        options: PutMultipartOptions,
    ) -> Result<Box<dyn MultipartUpload>> {
        self.inner.put_multipart_opts(location, options).await
    }

    fn delete_stream(
        &self,
        locations: BoxStream<'static, Result<Path>>,
    ) -> BoxStream<'static, Result<Path>> {
        self.inner.delete_stream(locations)
    }

    async fn copy_opts(&self, from: &Path, to: &Path, options: CopyOptions) -> Result<()> {
        self.inner.copy_opts(from, to, options).await
    }
}
