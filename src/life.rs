
struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl <'a>ImportantExcerpt<'a> {
    fn new(part: &'a str) -> ImportantExcerpt<'a> {
        ImportantExcerpt { part }
    }

    fn level(&self) -> i32 {
        3
    }
    
    fn print_part(&self) {
        println!("Part: {}, level: {}", self.part, self.level());
    }
}

struct XImport<'a> {
    import_excerpt: ImportantExcerpt<'a>
}

impl <'a>XImport<'a> {
    fn new(import_excerpt: ImportantExcerpt<'a>) -> XImport<'a> {
        XImport { import_excerpt }
    }

    fn print_import(&self) {
        self.import_excerpt.print_part();
    }
}


fn main() {
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().expect("Could not find a '.'");
    let i = ImportantExcerpt::new(first_sentence);
    let x_import = XImport::new(i);
    x_import.print_import();
}