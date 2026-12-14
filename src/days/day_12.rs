use char_enum_derive::CharEnum;

use aoclib_rs::prep_io;

#[derive(CharEnum)]
enum Test {
    #[char('a')]
    A,
    #[char('b')]
    B,
    #[char('b')]
    #[unrelated]
    C,
}

#[derive(CharEnum)]
enum R {}
enum F {
    Tile,
    Upper,
    Down,
}

//#[derive(CharEnum)]
struct Abc {}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut _writer, _contents) = prep_io(&mut contents, 12, example).unwrap();

    todo!();
}
