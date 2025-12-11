// examples/basic.rs or in your main.rs
use struct_mem::{DeepMem, MemTree, StructMem, report_deep, report_stack, report_tree, track_deep};

#[derive(StructMem, DeepMem, MemTree)]
struct Person {
    name: String,
    age: u32,
    hobbies: Vec<String>,
}

#[derive(StructMem, DeepMem, MemTree)]
struct Team {
    name: String,
    members: Vec<Person>,
    metadata: std::collections::HashMap<String, String>,
}

#[derive(StructMem, DeepMem, MemTree)]
struct Config<T> {
    value: T,
    cached: Option<Vec<String>>,
}

fn main() {
    println!("=== Basic Usage ===\n");
    
    let person = Person {
        name: "Alice".to_string(),
        age: 30,
        hobbies: vec!["reading".to_string(), "coding".to_string()],
    };

    // Method 1: Using traits directly
    println!("Stack size: {}", person.stack_size());
    println!("Heap bytes: {}", person.heap_bytes());
    println!("Total bytes: {}", person.total_bytes());
    println!();

    // Method 2: Using convenience functions
    report_stack!(&person);
    report_deep!(&person);
    println!();

    // Method 3: Memory tree (most detailed)
    report_tree!(&person);
    println!();

    println!("=== Complex Structure ===\n");
    
    let team = Team {
        name: "Engineering".to_string(),
        members: vec![
            Person {
                name: "Bob".to_string(),
                age: 25,
                hobbies: vec!["gaming".to_string()],
            },
            Person {
                name: "Charlie".to_string(),
                age: 35,
                hobbies: vec!["hiking".to_string(), "photography".to_string()],
            },
        ],
        metadata: [
            ("department".to_string(), "R&D".to_string()),
            ("location".to_string(), "Remote".to_string()),
        ].iter().cloned().collect(),
    };

    report_tree!(&team);
    println!();

    println!("=== Generic Types ===\n");
    
    let config: Config<Vec<u32>> = Config {
        value: vec![1, 2, 3, 4, 5],
        cached: Some(vec!["cache1".to_string(), "cache2".to_string()]),
    };

    report_tree!(&config);
    println!();

    println!("=== Track Expression ===\n");
    
    // Track memory while building
    let result = track_deep!({
        let mut v = Vec::new();
        for i in 0..1000 {
            v.push(format!("Item {}", i));
        }
        v
    });

    println!("Built vector with {} items", result.len());
    println!();

    println!("=== Collection Comparisons ===\n");
    
    // Compare different collection types
    let vec_data: Vec<String> = (0..100).map(|i| format!("item{}", i)).collect();
    let hash_data: std::collections::HashSet<String> = (0..100).map(|i| format!("item{}", i)).collect();
    
    println!("Vec<String> with 100 items:");
    report_deep!(&vec_data);
    println!();
    
    println!("HashSet<String> with 100 items:");
    report_deep!(&hash_data);
}
