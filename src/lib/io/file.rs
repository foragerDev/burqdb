use crate::memory::{DBHeader, Frame};
use anyhow::{self, Result};
use std::fs::File as OsFile;
use std::os::unix::fs::FileExt;
use std::sync::{Arc, Mutex};

const PAGE_SIZE: usize = 4096;

pub struct DbFile {
    // Later we will add configurations, for now let's do simple thing
    pub file: Arc<OsFile>,
    pub forced_sync: bool,
    sync_lock: Mutex<()>,
}

impl DbFile {
    pub fn new(file: Arc<OsFile>, forced_sync: bool) -> Self {
        DbFile {
            file,
            forced_sync,
            sync_lock: Mutex::new(()),
        }
    }

    pub fn read_page(&self, page_id: usize) -> Result<Frame> {
        let offset = size_of::<DBHeader>() as u64 + (page_id as u64 * PAGE_SIZE as u64);

        let mut buffer = vec![0u8; PAGE_SIZE as usize];
        self.file.read_at(&mut buffer, offset)?;

        Ok(Frame::from(buffer.into_boxed_slice()))
    }

    pub fn write_page(&self, page_id: usize, data: Box<[u8]>) -> Result<()> {
        if data.len() != PAGE_SIZE {
            anyhow::bail!("write_page: data length {} != PAGE_SIZE", data.len())
        }
        let offset = size_of::<DBHeader>() as u64 + (page_id as u64 * PAGE_SIZE as u64);

        self.file.write_at(&data, offset)?;

        self.sync()?;

        Ok(())
    }


    pub fn sync(&self) -> Result<()>{
        if self.forced_sync {
            let _g = self. sync_lock.lock().unwrap();
            self.file.sync_all()?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;


}
