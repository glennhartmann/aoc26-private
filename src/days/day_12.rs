use char_enum_derive::CharEnum;

use aoclib_rs::prep_io;

#[derive(CharEnum)]
enum Test {
    #[char('a')]
    A,
    #[char('b')]
    B,
    #[char('b')]
    C,
}

#[derive(CharEnum)]
enum F {
    #[char('a' 'b')]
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
