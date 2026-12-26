use std::collections::VecDeque;
pub const HISTORY_CAPACITY: usize = 120;
pub const SAMPLE_INTERVAL_MS: u64 = 1000;
#[derive(Debug, Clone)]
pub struct History<T> {
    samples: VecDeque<T>,
    capacity: usize,
}
impl<T> Default for History<T> {
    fn default() -> Self {
        Self {
            samples: VecDeque::with_capacity(HISTORY_CAPACITY),
            capacity: HISTORY_CAPACITY,
        }
    }
}
impl<T> History<T> {
    pub fn push(&mut self, value: T) {
        if self.samples.len() >= self.capacity {
            self.samples.pop_front();
        }
        self.samples.push_back(value);
    }
    pub fn samples(&self) -> &VecDeque<T> {
        &self.samples
    }
    pub fn latest(&self) -> Option<&T> {
        self.samples.back()
    }
    pub fn clear(&mut self) {
        self.samples.clear();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_history() {
        let mut h = History::default();
        for i in 0..200 {
            h.push(i);
        }
        assert_eq!(h.samples().len(), 120);
        assert_eq!(h.samples().front(), Some(&80));
        assert_eq!(h.latest(), Some(&199));
    }
    #[test]
    fn empty_history() {
        let h = History::<u32>::default();
        assert!(h.latest().is_none());
    }
    #[test]
    fn clear_history() {
        let mut h = History::default();
        h.push(1);
        h.clear();
        assert!(h.samples().is_empty());
    }
}
