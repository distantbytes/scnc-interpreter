use colored::Colorize;

pub mod compiler_io;

fn main() {
    //println!("Hello, world!");
    let arguments = compiler_io::get_args();
    //dbg!(&arguments);

    parse_args(arguments);
}

fn parse_args(mut args: Vec<String>) {
    args.remove(0);
    if args.is_empty() {
        //dbg!("No arguments recieved.");
        no_args();
    }
    else {
        eprintln!("{}{:?}", "unrecognized arguments: ".bright_red().bold(), args);
        std::process::exit(1);
    }
}

fn no_args(){
    const EXAMPLE_CODE: &str = include_str!("res/example");
    let edited = compiler_io::get_editor_input(EXAMPLE_CODE);
    //dbg!(&edited);
    /*for stage in 0..=100 {
        compiler_io::update_progress(stage as f32);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }*/
    static HEAD: &str = include_str!("res/head");
    dbg!(HEAD);
}