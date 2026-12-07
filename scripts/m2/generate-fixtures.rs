//! Uses CBVault's independent, MIT-licensed test-only builders at fa7e011.
use cbvault_fixtures::{TempDb, classic::{self, Builder, Tok}, twocbh};
use gigachess::Board;
use std::{fs, path::Path};
fn copy(db: &TempDb, dest: &Path) {
    fs::create_dir_all(dest).unwrap();
    for entry in fs::read_dir(db.dir()).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), dest.join(entry.file_name())).unwrap();
    }
}
fn main() {
    let root = std::env::args().nth(1).unwrap();
    let root = Path::new(&root);
    let mut classic = Builder::new();
    let tokens = [Tok::Mv("e2e4"), Tok::Mv("e7e5"), Tok::Var, Tok::Mv("f1c4"), Tok::End, Tok::Mv("g1f3"), Tok::End];
    let rec = classic::move_record(0, None, None, &classic::encode(&Board::startpos(), &tokens, 0, false));
    classic.game(&rec);
    classic.text(&[(1, b"Guiding text")]);
    copy(&classic.write("classic"), &root.join("classic"));

    let temp = TempDb::create("modern");
    let mut modern = twocbh::Builder::new();
    let words = twocbh::words(&mut Board::startpos(), "e2e4 e7e5 g1f3 b8c6");
    let offset = modern.moves(1, &words);
    let ann = twocbh::annotations(&[(-1, vec![twocbh::text_annotation(true, 1, "Pre-game comment")]), (0, vec![twocbh::symbols_annotation(1, 0, 0)])]);
    let ann_offset = modern.annotations(&ann);
    modern.annotated_game(offset, ann_offset)[0x18..0x58].fill(0xff);
    modern.deleted_game(offset);
    modern.write_to(&temp);
    copy(&temp, &root.join("modern"));
}
