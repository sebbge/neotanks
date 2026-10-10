use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

pub type Ids = Arc<Mutex<IdAllocator>>;

pub struct IdAllocator {
  generations: Vec<u32>,
  free_list: VecDeque<u32>,
  serial: u32,
}
impl IdAllocator {
  pub fn new() -> Arc<Mutex<Self>> {
    Arc::new(Mutex::new(Self { generations: Vec::new(), free_list: VecDeque::new(), serial: 0 }))
  }

  pub fn next_serial(&mut self) -> u32 {
    self.serial = self.serial.wrapping_add(1);
    self.serial
  }

  pub fn alloc(&mut self) -> u32 {
    match self.free_list.pop_front() {
      Some(index) => {
        self.generations[index as usize] = self.generations[index as usize].wrapping_add(1);
        index
      }
      None => {
        let index = self.generations.len() as u32;
        self.generations.push(0);
        index
      }
    }
  }

  pub fn free(&mut self, index: u32) {
    if (index as usize) < self.generations.len() {
      self.free_list.push_back(index);
    }
  }

  pub fn generation_of(&self, index: u32) -> u32 {
    self.generations.get(index as usize).copied().unwrap_or(0)
  }
}
