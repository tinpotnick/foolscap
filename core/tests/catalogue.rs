//! What a catalogue answers when asked for a name (SPEC.md §6.3).

use foolscap_core::catalogue::{question, read, read_fyyd, read_from, Answer, APPLE};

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

#[test]
fn fyyds_answer_is_read_the_same_way() {
    let text = r#"{"status":1,"msg":"ok","data":[
      {"title":"The History of Rome","xmlURL":"https://feeds.example.org/rome","author":"Mike Duncan","imgURL":"https://img.example.org/big.jpg","thumbImageURL":"https://img.example.org/thumb.jpg","paymentURL":"None"},
      {"title":"Quiet","xmlURL":"https://feeds.example.org/quiet","author":"None","imgURL":"None"},
      {"title":"No feed","xmlURL":""}
    ]}"#;
    let found = read_fyyd(text).unwrap();
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].by.as_deref(), Some("Mike Duncan"));
    assert_eq!(found[0].picture.as_deref(), Some("https://img.example.org/thumb.jpg"));
    // fyyd writes the word None where it has nothing.
    assert_eq!((found[1].by.clone(), found[1].picture.clone()), (None, None));
    assert_eq!(read_from("fyyd", text).unwrap(), found);
    assert_eq!(read_from("someone", text).unwrap_err().0, "that is not a catalogue this app can ask");
}
