//! Phoenix Standard Library

pub mod io;
pub mod array;
pub mod string;
pub mod math;

pub use io::{print, println, read_line};
pub use array::{array_len, array_push, array_pop};
pub use string::{string_len, string_concat, string_substring};
pub use math::{math_abs, math_min, math_max, math_round};
