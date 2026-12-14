//! What a catalogue answers when asked for a name (SPEC.md §6.3).

use foolscap_core::catalogue::{question, read, Answer, APPLE};

#[test]
fn apples_answer_is_read_and_only_what_can_be_followed_is_kept() {
    let found = read(include_str!("catalogue/apple.json")).unwrap();
    assert_eq!(
        found,
        vec![
            Answer {
                title: "The History of Rome".into(),
                by: Some("Mike Duncan".into()),
                address: "https://feeds.example.org/rome".into(),
                picture: Some("https://img.example.org/rome100.jpg".into()),
                subject: Some("History".into()),
            },
            Answer {
                title: "Rome, Mostly".into(),
                by: None,
                address: "http://feeds.example.org/mostly".into(),
                picture: None,
                subject: Some("Society & Culture".into()),
            },
        ]
    );
}

#[test]
fn an_answer_that_is_not_one_is_said_plainly() {
    assert_eq!(read("<html>busy</html>").unwrap_err().0, "the catalogue's answer could not be read");
    assert_eq!(read("{}").unwrap_err().0, "the catalogue's answer could not be read");
}

#[test]
fn only_the_words_typed_are_sent() {
    assert_eq!(question(APPLE, " rest is history & more "), format!("{APPLE}rest+is+history+%26+more"));
}
