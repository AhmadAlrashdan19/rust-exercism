pub fn reverse(input: &str) -> String {
    let vec = input.split("").collect::<Vec<_>>();
    let mut reversed_vec: Vec<&str> = vec![];

    for letter in vec.iter().rev() {
        reversed_vec.push(*letter);
    }

    reversed_vec.join("")
}