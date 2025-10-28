use std::collections::HashMap;

fn main() {
    let integers = vec![7, 1, 5, 8, 4, 6, 3, 9, 0, 2];
    let mut sorted = integers.clone();
    sorted.sort_unstable();

    println!("Original vector: {integers:?}");
    println!("Sorted vector: {sorted:?}");
   
    
    let median: f32 = if sorted.len().is_multiple_of(2) {
       let (middle_start, middle_end) = (sorted[(sorted.len()/2) - 1] as f32, sorted[sorted.len()/2] as f32);
       (middle_start + middle_end)/2.0
    } else {
       sorted[(sorted.len()-1)/2] as f32
    };
    println!("Median value: {median}");      

    let mut rep = HashMap::new();

    for integer in integers.iter() {
        let count = rep.entry(integer).or_insert(0);
        *count += 1;
    }

    if let Some(&max_freq) =  rep.values().max() {
        rep.retain(|_, &mut frequency| frequency == max_freq);
        // Emulate null behavior.
        let modal = if rep.len() != integers.len() {
            Some(rep.keys())
        } else {
            None
        };
        
        // Instead of matching a variable, it could've printed the values in the previous block.
        match modal {
           Some(keys) => println!("Modal value{}: {:?}", if keys.len() > 1 {"s"} else {""}, keys),
           None => println!("Modal value: None"),
        };
    }
}
