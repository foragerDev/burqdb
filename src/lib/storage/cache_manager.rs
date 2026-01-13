use crate::{io::file::DbFile, storage::slotted_page::SlottedPage};
use std::{collections::HashMap, sync::Arc};




trait CacheStrategy {
    fn get_page(&self, page_id: u64);
    fn put_page(&self, page_id: u64, data: Vec<u8>);
    fn evict_page(&self, page_id: u64);
}

pub struct CacheManager {
    cache_strategy: Box<dyn CacheStrategy>,
    dbfile: Arc<DbFile>,
}

impl CacheManager {
    pub fn new(cache_strategy: Box<dyn CacheStrategy>, dbfile: Arc<DbFile>) -> Self {
        CacheManager {
            cache_strategy: cache_strategy,
            dbfile: dbfile,
        }
    }

    pub fn default(dbfile: Arc<DbFile>) -> Self {
        let cache_strategy = Box::new(ClockCacheStrategy::new(1024)); // Default capacity
        CacheManager {
            cache_strategy: cache_strategy,
            dbfile: dbfile,
        }
    }


    pub fn get_page(&self, page_id: u64) {
        println!("Getting page with ID: {}", page_id);
    }

    pub fn put_page(&self, page_id: u64, data: Vec<u8>) {
        println!("Putting page with ID: {}", page_id);
    }

    pub fn evict_page(&self, page_id: u64) {
        println!("Evicting page with ID: {}", page_id);
    }
}



struct PageFrame {
    data: Vec<u8>,
    dirty: bool,
    pin_count: usize,
}


struct ClockCacheStrategy {
    capacity: usize,
    clock_hand: usize,
    pages: HashMap<u64, PageFrame>,
    reference_bits: HashMap<u64, bool>,
}


impl ClockCacheStrategy {
    pub fn new(capacity: usize) -> Self {
        ClockCacheStrategy {
            capacity,
            clock_hand: 0,
            pages: HashMap::with_capacity(capacity),
            reference_bits: HashMap::with_capacity(capacity),
        }
    }

    pub fn advance_clock_hand(&mut self) {
        self.clock_hand = (self.clock_hand + 1) % self.capacity;
    }

    pub fn find_victim_page(&mut self) -> Option<u64> {
        for _ in 0..self.capacity {
            let page_id = self.clock_hand as u64;
            if let Some(&referenced) = self.reference_bits.get(&page_id) {
                if !referenced {
                    return Some(page_id);
                } else {
                    self.reference_bits.insert(page_id, false);
                }
            }
            self.advance_clock_hand();
        }
        None
    }

}

impl CacheStrategy for ClockCacheStrategy {
    fn get_page(&self, page_id: u64) {
        println!("ClockCacheStrategy: Getting page with ID: {}", page_id);
    }

    fn put_page(&self, page_id: u64, data: Vec<u8>) {
        println!("ClockCacheStrategy: Putting page with ID: {}", page_id);
    }

    fn evict_page(&self, page_id: u64) {
        println!("ClockCacheStrategy: Evicting page with ID: {}", page_id);
    }
}




