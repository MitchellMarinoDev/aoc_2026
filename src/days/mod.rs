mod d01;
mod d02;
mod d03;
mod d04;
mod d05;
mod d06;
mod d07;
mod d08;
mod d09;
mod d10;
mod d11;
mod d12;

mod day;
#[cfg(test)]
mod test;

pub use day::{Day, Solution};

pub const DAYS: [Day; 12] = [
    Day::new(01, d01::solve),
    Day::new(02, d02::solve),
    Day::new(03, d03::solve),
    Day::new(04, d04::solve),
    Day::new(05, d05::solve),
    Day::new(06, d06::solve),
    Day::new(07, d07::solve),
    Day::new(08, d08::solve),
    Day::new(09, d09::solve),
    Day::new(10, d10::solve),
    Day::new(11, d11::solve),
    Day::new(12, d12::solve),
];
