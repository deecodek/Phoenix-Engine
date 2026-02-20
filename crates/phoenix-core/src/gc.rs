//! Simple Garbage Collector for Phoenix VM
//!
//! Uses a mark-and-sweep algorithm

use crate::types::Value;

/// Garbage collector for managing heap-allocated values
pub struct GarbageCollector {
    /// Number of allocations since last GC
    allocations: usize,
    /// Threshold for triggering GC
    gc_threshold: usize,
}

impl GarbageCollector {
    pub fn new() -> Self {
        Self {
            allocations: 0,
            gc_threshold: 100,
        }
    }
    
    /// Record an allocation
    pub fn allocate(&mut self) {
        self.allocations += 1;
    }
    
    /// Check if GC should run
    pub fn should_collect(&self) -> bool {
        self.allocations >= self.gc_threshold
    }
    
    /// Run garbage collection
    pub fn collect(&mut self, _roots: &[Value]) {
        // For now, this is a stub
        // A full implementation would:
        // 1. Mark all reachable objects from roots
        // 2. Sweep unmarked objects
        
        self.allocations = 0;
        self.gc_threshold = (self.gc_threshold as f64 * 1.5) as usize;
    }
    
    /// Force a collection
    pub fn collect_all(&mut self, roots: &[Value]) {
        self.collect(roots);
    }
}

impl Default for GarbageCollector {
    fn default() -> Self {
        Self::new()
    }
}
