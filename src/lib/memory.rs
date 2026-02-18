use std::convert::From;

pub struct Frame {
    mem: Box<[u8]>,
}

impl Frame {
    pub fn new(page_size: usize) -> Self {
        Frame {
            mem: vec![0; page_size].into_boxed_slice(),
        }
    }
}


impl From<Box<[u8]>> for Frame {
    fn from(data: Box<[u8]>) -> Self {
        Self {
            mem: data
        }
    }
} 

static MAGIC_STR: &str = "burqdb";
// Other details will be added later
pub struct DBHeader {
    magic_string: &'static str,
}
