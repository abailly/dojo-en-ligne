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

#[cfg(test)]
mod test {
    use super::*;
    use std::process::Command;

    #[test]
    fn tutu(){
        let command = Command::new("cargo").arg("run").output().expect("Ne peut pas lire output");
        assert!(command.status.success());
    }
}
