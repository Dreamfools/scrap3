use lockfree_object_pool::{LinearObjectPool, LinearReusable};
use std::io;
use std::io::Write;
use tracing_subscriber::fmt::MakeWriter;

pub struct QuadLog {
    pool: LinearObjectPool<Vec<u8>>, // spans: Vec<>
}

impl Default for QuadLog {
    fn default() -> Self {
        Self {
            pool: LinearObjectPool::new(|| Vec::with_capacity(128), |v| v.clear()),
        }
    }
}

impl<'a> MakeWriter<'a> for QuadLog {
    type Writer = QuadLogWriter<'a>;

    fn make_writer(&'a self) -> Self::Writer {
        QuadLogWriter(self.pool.pull())
    }
}

pub struct QuadLogWriter<'a>(LinearReusable<'a, Vec<u8>>);

impl<'a> Write for QuadLogWriter<'a> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        // write on drop
        Ok(())
    }
}

impl Drop for QuadLogWriter<'_> {
    fn drop(&mut self) {
        let msg = String::from_utf8_lossy(&self.0);
        let msg = msg.trim();
        if msg.is_empty() {
            return;
        }

        if msg.starts_with(r#"{"level":"ERROR""#) {
            macroquad::logging::error!("{}", msg)
        } else if msg.starts_with(r#"{"level":"WARN""#) {
            macroquad::logging::warn!("{}", msg)
        } else if msg.starts_with(r#"{"level":"INFO""#) {
            macroquad::logging::info!("{}", msg)
        } else if msg.starts_with(r#"{"level":"DEBUG""#) {
            macroquad::logging::debug!("{}", msg)
        } else if msg.starts_with(r#"{"level":"TRACE""#) {
            macroquad::logging::trace!("{}", msg)
        } else {
            macroquad::logging::error!("Log with unknown log level: {}", msg);
        }
    }
}
