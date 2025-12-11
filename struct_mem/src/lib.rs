//! struct_mem
//!
//! Memory analysis toolkit for Rust structs.
//!
//! Provides:
//! - `StructMem`: Stack/layout size analysis
//! - `DeepMem`: Approximate deep memory usage (heap + nested)
//! - `MemTree`: Hierarchical memory breakdown by field
//! - Derive macros: `#[derive(StructMem, DeepMem, MemTree)]`
//! - Convenience macros: `track_stack!`, `track_deep!`, `report_stack!`, `report_deep!`, `report_tree!`
//!
//! # NOTE
//! `DeepMem` provides *estimates*. Collection internals (HashMap buckets,
//! BTreeMap node overhead, etc.) are approximated conservatively.
//!
//! # Examples
//!
//! ```ignore
//! use struct_mem::{StructMem, DeepMem, MemTree};
//!
//! #[derive(StructMem, DeepMem, MemTree)]
//! struct MyData {
//!     items: Vec<String>,
//!     count: usize,
//! }
//!
//! let data = MyData {
//!     items: vec!["hello".to_string(), "world".to_string()],
//!     count: 2,
//! };
//!
//! report_stack!(&data);
//! report_deep!(&data);
//! report_tree!(&data);
//! ```

pub use struct_mem_derive::{DeepMem, MemTree, StructMem};

use std::any::type_name;
use std::mem::{size_of, size_of_val};

/// Provides compile-time stack size information for a type.
pub trait StructMem {
    /// The size of this type on the stack (same as `std::mem::size_of::<Self>()`).
    const STACK_SIZE: usize;

    /// Returns the stack size of this value.
    #[inline]
    fn stack_size(&self) -> usize {
        Self::STACK_SIZE
    }

    /// Prints the stack size of this type.
    #[inline]
    fn print_stack_size(&self) {
        println!("{} stack size: {} bytes", type_name::<Self>(), Self::STACK_SIZE);
    }
}

/// Provides approximate deep memory usage (heap + nested allocations).
pub trait DeepMem {
    /// Returns approximate heap bytes directly or indirectly owned by `self`.
    /// 
    /// This is an estimate and may not account for all allocator overhead.
    fn heap_bytes(&self) -> usize;

    /// Returns total memory usage (stack + heap).
    #[inline]
    fn total_bytes(&self) -> usize {
        size_of_val(self) + self.heap_bytes()
    }

    /// Prints deep memory usage breakdown.
    #[inline]
    fn print_deep_size(&self) {
        let stack = size_of_val(self);
        let heap = self.heap_bytes();
        println!(
            "{} deep size ~ stack: {} bytes, heap: {} bytes, total: {} bytes",
            type_name::<Self>(),
            stack,
            heap,
            stack + heap
        );
    }
}

/// Prints a hierarchical memory breakdown.
///
/// Output format:
/// ```text
/// TypeName -> total bytes (stack: X, heap: Y)
///     ....field1 -> total bytes (stack: X, heap: Y)
///     ....field2 -> total bytes (stack: X, heap: Y)
/// ```
///
/// This is intentionally 1-level. Extend for recursive trees if needed.
pub trait MemTree: StructMem + DeepMem {
    /// Prints the memory tree for this value.
    fn print_mem_tree(&self);
}

macro_rules! impl_primitive {
    ($($t:ty),* $(,)?) => {
        $(
            impl StructMem for $t {
                const STACK_SIZE: usize = size_of::<$t>();
            }
            
            impl DeepMem for $t {
                #[inline]
                fn heap_bytes(&self) -> usize { 0 }
            }
        )*
    };
}

impl_primitive!(
    u8, u16, u32, u64, u128, usize,
    i8, i16, i32, i64, i128, isize,
    f32, f64,
    bool, char,
);

impl DeepMem for &str {
    #[inline]
    fn heap_bytes(&self) -> usize { 
        // &str doesn't own its data
        0 
    }
}

impl<T> DeepMem for &T {
    #[inline]
    fn heap_bytes(&self) -> usize {
        // References don't own heap data
        0
    }
}

impl<T> DeepMem for &mut T {
    #[inline]
    fn heap_bytes(&self) -> usize {
        // Mutable references don't own heap data
        0
    }
}

impl<T: DeepMem> StructMem for Option<T> {
    const STACK_SIZE: usize = size_of::<Option<T>>();
}

impl<T: DeepMem> DeepMem for Option<T> {
    fn heap_bytes(&self) -> usize {
        match self {
            Some(v) => v.heap_bytes(),
            None => 0,
        }
    }
}

impl<T: DeepMem, E: DeepMem> StructMem for Result<T, E> {
    const STACK_SIZE: usize = size_of::<Result<T, E>>();
}

impl<T: DeepMem, E: DeepMem> DeepMem for Result<T, E> {
    fn heap_bytes(&self) -> usize {
        match self {
            Ok(v) => v.heap_bytes(),
            Err(e) => e.heap_bytes(),
        }
    }
}

impl<T: DeepMem> StructMem for Box<T> {
    const STACK_SIZE: usize = size_of::<Box<T>>();
}

impl<T: DeepMem> DeepMem for Box<T> {
    fn heap_bytes(&self) -> usize {
        // Box owns the heap allocation plus any nested heap
        size_of::<T>() + (**self).heap_bytes()
    }
}

impl StructMem for String {
    const STACK_SIZE: usize = size_of::<String>();
}

impl DeepMem for String {
    fn heap_bytes(&self) -> usize {
        // String's heap buffer capacity
        self.capacity()
    }
}

impl<T: DeepMem> StructMem for Vec<T> {
    const STACK_SIZE: usize = size_of::<Vec<T>>();
}

impl<T: DeepMem> DeepMem for Vec<T> {
    fn heap_bytes(&self) -> usize {
        // Vec's heap buffer capacity
        let cap_bytes = self.capacity() * size_of::<T>();
        // Plus any nested heap in elements
        let nested: usize = self.iter().map(|x| x.heap_bytes()).sum();
        cap_bytes + nested
    }
}

impl<T: DeepMem> StructMem for std::collections::VecDeque<T> {
    const STACK_SIZE: usize = size_of::<std::collections::VecDeque<T>>();
}

impl<T: DeepMem> DeepMem for std::collections::VecDeque<T> {
    fn heap_bytes(&self) -> usize {
        let cap_bytes = self.capacity() * size_of::<T>();
        let nested: usize = self.iter().map(|x| x.heap_bytes()).sum();
        cap_bytes + nested
    }
}

impl<T: DeepMem> StructMem for std::collections::LinkedList<T> {
    const STACK_SIZE: usize = size_of::<std::collections::LinkedList<T>>();
}

impl<T: DeepMem> DeepMem for std::collections::LinkedList<T> {
    fn heap_bytes(&self) -> usize {
        // Each node is heap allocated
        let node_overhead = self.len() * size_of::<T>();
        let nested: usize = self.iter().map(|x| x.heap_bytes()).sum();
        node_overhead + nested
    }
}

impl<K: DeepMem, V: DeepMem> StructMem for std::collections::HashMap<K, V> {
    const STACK_SIZE: usize = size_of::<std::collections::HashMap<K, V>>();
}

impl<K: DeepMem, V: DeepMem> DeepMem for std::collections::HashMap<K, V> {
    fn heap_bytes(&self) -> usize {
        // HashMap bucket capacity
        let cap = self.capacity();
        let bucket_bytes = cap * (size_of::<K>() + size_of::<V>());
        // Plus nested heap in keys/values
        let nested: usize = self.iter()
            .map(|(k, v)| k.heap_bytes() + v.heap_bytes())
            .sum();
        bucket_bytes + nested
    }
}

impl<T: DeepMem> StructMem for std::collections::HashSet<T> {
    const STACK_SIZE: usize = size_of::<std::collections::HashSet<T>>();
}

impl<T: DeepMem> DeepMem for std::collections::HashSet<T> {
    fn heap_bytes(&self) -> usize {
        let cap = self.capacity();
        let bucket_bytes = cap * size_of::<T>();
        let nested: usize = self.iter().map(|x| x.heap_bytes()).sum();
        bucket_bytes + nested
    }
}

impl<K: DeepMem + Ord, V: DeepMem> StructMem for std::collections::BTreeMap<K, V> {
    const STACK_SIZE: usize = size_of::<std::collections::BTreeMap<K, V>>();
}

impl<K: DeepMem + Ord, V: DeepMem> DeepMem for std::collections::BTreeMap<K, V> {
    fn heap_bytes(&self) -> usize {
        let data_bytes = self.len() * (size_of::<K>() + size_of::<V>());
        let nested: usize = self.iter()
            .map(|(k, v)| k.heap_bytes() + v.heap_bytes())
            .sum();
        data_bytes + nested
    }
}

impl<T: DeepMem + Ord> StructMem for std::collections::BTreeSet<T> {
    const STACK_SIZE: usize = size_of::<std::collections::BTreeSet<T>>();
}

impl<T: DeepMem + Ord> DeepMem for std::collections::BTreeSet<T> {
    fn heap_bytes(&self) -> usize {
        let data_bytes = self.len() * size_of::<T>();
        let nested: usize = self.iter().map(|x| x.heap_bytes()).sum();
        data_bytes + nested
    }
}

impl<T: DeepMem> StructMem for std::collections::BinaryHeap<T> {
    const STACK_SIZE: usize = size_of::<std::collections::BinaryHeap<T>>();
}

impl<T: DeepMem> DeepMem for std::collections::BinaryHeap<T> {
    fn heap_bytes(&self) -> usize {
        let cap_bytes = self.capacity() * size_of::<T>();
        let nested: usize = self.iter().map(|x| x.heap_bytes()).sum();
        cap_bytes + nested
    }
}

// Tuple implementations
impl<A: DeepMem, B: DeepMem> StructMem for (A, B) {
    const STACK_SIZE: usize = size_of::<(A, B)>();
}

impl<A: DeepMem, B: DeepMem> DeepMem for (A, B) {
    fn heap_bytes(&self) -> usize {
        self.0.heap_bytes() + self.1.heap_bytes()
    }
}

impl<A: DeepMem, B: DeepMem, C: DeepMem> StructMem for (A, B, C) {
    const STACK_SIZE: usize = size_of::<(A, B, C)>();
}

impl<A: DeepMem, B: DeepMem, C: DeepMem> DeepMem for (A, B, C) {
    fn heap_bytes(&self) -> usize {
        self.0.heap_bytes() + self.1.heap_bytes() + self.2.heap_bytes()
    }
}

impl<A: DeepMem, B: DeepMem, C: DeepMem, D: DeepMem> StructMem for (A, B, C, D) {
    const STACK_SIZE: usize = size_of::<(A, B, C, D)>();
}

impl<A: DeepMem, B: DeepMem, C: DeepMem, D: DeepMem> DeepMem for (A, B, C, D) {
    fn heap_bytes(&self) -> usize {
        self.0.heap_bytes() + self.1.heap_bytes() + self.2.heap_bytes() + self.3.heap_bytes()
    }
}

// Array implementations (for common sizes)
impl<T: DeepMem, const N: usize> StructMem for [T; N] {
    const STACK_SIZE: usize = size_of::<[T; N]>();
}

impl<T: DeepMem, const N: usize> DeepMem for [T; N] {
    fn heap_bytes(&self) -> usize {
        self.iter().map(|x| x.heap_bytes()).sum()
    }
}

/// Reports stack size of a value.
#[inline]
pub fn report_stack<T: StructMem>(value: &T) {
    value.print_stack_size();
}

/// Reports deep memory usage of a value.
#[inline]
pub fn report_deep<T: DeepMem>(value: &T) {
    let stack = size_of_val(value);
    let heap = value.heap_bytes();
    println!(
        "{} deep size ~ stack: {} bytes, heap: {} bytes, total: {} bytes",
        type_name::<T>(),
        stack,
        heap,
        stack + heap
    );
}

/// Reports memory tree of a value.
#[inline]
pub fn report_tree<T: MemTree>(value: &T) {
    value.print_mem_tree();
}

/// Reports stack size of a value.
///
/// # Example
/// ```ignore
/// let my_struct = MyStruct::new();
/// report_stack!(&my_struct);
/// ```
#[macro_export]
macro_rules! report_stack {
    ($val:expr) => {{
        $crate::report_stack($val);
    }};
}

/// Reports deep memory usage of a value.
///
/// # Example
/// ```ignore
/// let my_vec = vec![1, 2, 3];
/// report_deep!(&my_vec);
/// ```
#[macro_export]
macro_rules! report_deep {
    ($val:expr) => {{
        $crate::report_deep($val);
    }};
}

/// Reports memory tree of a value.
///
/// # Example
/// ```ignore
/// let my_struct = MyStruct::new();
/// report_tree!(&my_struct);
/// ```
#[macro_export]
macro_rules! report_tree {
    ($val:expr) => {{
        $crate::report_tree($val);
    }};
}

/// Evaluates an expression and reports its stack size.
///
/// # Example
/// ```ignore
/// let result = track_stack!(expensive_computation());
/// ```
#[macro_export]
macro_rules! track_stack {
    ($expr:expr) => {{
        let v = $expr;
        $crate::report_stack(&v);
        v
    }};
}

/// Evaluates an expression and reports its deep memory usage.
///
/// # Example
/// ```ignore
/// let result = track_deep!(build_large_structure());
/// ```
#[macro_export]
macro_rules! track_deep {
    ($expr:expr) => {{
        let v = $expr;
        $crate::report_deep(&v);
        v
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_primitive_heap_bytes() {
        assert_eq!(42u32.heap_bytes(), 0);
        assert_eq!(3.14f64.heap_bytes(), 0);
        assert_eq!(true.heap_bytes(), 0);
    }

    #[test]
    fn test_string_heap_bytes() {
        let s = String::from("hello");
        assert!(s.heap_bytes() >= 5);
    }

    #[test]
    fn test_vec_heap_bytes() {
        let v = vec![1, 2, 3, 4, 5];
        let expected = v.capacity() * size_of::<i32>();
        assert_eq!(v.heap_bytes(), expected);
    }

    #[test]
    fn test_option_heap_bytes() {
        let some = Some(String::from("test"));
        assert!(some.heap_bytes() >= 4);
        
        let none: Option<String> = None;
        assert_eq!(none.heap_bytes(), 0);
    }

    #[test]
    fn test_box_heap_bytes() {
        let b = Box::new(42u32);
        assert_eq!(b.heap_bytes(), size_of::<u32>());
    }
}
