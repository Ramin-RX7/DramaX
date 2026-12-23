pub(super) fn permute(characters: &[char], order: impl IntoIterator<Item = usize>) -> String {
    order
        .into_iter()
        .map(|position| characters[position])
        .collect()
}

pub(super) fn unpermute(characters: &[char], order: impl IntoIterator<Item = usize>) -> String {
    let mut output = vec!['\0'; characters.len()];
    for (position, &character) in order.into_iter().zip(characters) {
        output[position] = character;
    }
    output.into_iter().collect()
}
