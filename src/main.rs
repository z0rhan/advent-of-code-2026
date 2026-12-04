mod solutions;

fn main() {
    let args = std::env::args().collect::<Vec<String>>();
    assert_eq!(args.len(), 2, "Usage: {} <puzzle_number>", args[0]);

    let puzzle_num: u8 = match args[1].clone().parse() {
        Ok(val) => val,
        Err(_) => {
            eprintln!("<puzzle_number> must be numeric");
            std::process::exit(1);
        }
    };

    match puzzle_num {
        1 => {
            let inputs = solutions::puzzle1::get_input();
            solutions::puzzle1::solve_part_1(&inputs);
            solutions::puzzle1::solve_part_2(&inputs);
        }

        _ => {
            eprintln!("Unexpected <puzzle_number>: {puzzle_num}");
            std::process::exit(1);
        }
    }
}
