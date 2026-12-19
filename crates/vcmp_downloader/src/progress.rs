pub trait IProgress {
    fn set_max_file_counts(&mut self, count: usize);
    fn set_current_file_count(&mut self, count: usize);
    fn increase_current_file_count(&mut self);
    fn decrease_current_file_count(&mut self);

    fn set_max_bytes(&mut self, size: usize);
    fn set_current_bytes(&mut self, size: usize);
    fn increase_current_bytes(&mut self, size: usize);
    fn decrease_current_bytes(&mut self, size: usize);
}
