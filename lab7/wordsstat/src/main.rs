use std::{
    collections::HashMap,
    fs::read_to_string,
};

fn words_stats(words: &Vec<String>) -> HashMap<String, i32> {
    words.iter().fold(HashMap::new(), |mut acc, word| {
        *acc.entry(word.to_string()).or_insert(0) += 1;
        acc
    })
}

fn hash_map_words_stats_poem() {
    let poem = read_to_string("pan-tadeusz.txt").unwrap();
 
    let stats = words_stats(&split_to_words(&poem));
    let sorted_stats = sort_stats(&stats);
    println!("{:?}", &sorted_stats[..20]);
}
 
 
fn split_to_words(s: &str) -> Vec<String> {
    let mut words = Vec::new();
    for word in s.split_whitespace() {
        let unified_word = word.trim_matches(|c| char::is_ascii_punctuation(&c)).to_lowercase();
        words.push(unified_word);
    }
    words
}
 
fn sort_stats(stats : &HashMap<String, i32>) -> Vec<(&str, i32)> {
    let mut sorted_stats : Vec<(&str, i32)> = Vec::new();
    for (word, count) in stats.iter() {
        sorted_stats.push((word, *count));
    }
 
    sorted_stats.sort_by(|(_, c1), (_, c2)| c2.partial_cmp(c1).expect("FAILED"));
 
    sorted_stats
}