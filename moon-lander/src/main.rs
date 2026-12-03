pub mod lander;

use crate::lander::*;

fn main() {
    process();
}

pub fn process() {
    let mut module = make_module_lunaire(ALTITUDE_INITIALE);
    while altitude(&module) > 0.0 {
        println!("{}", altitude(&module));
        module = evolue(&module);
    }
}
