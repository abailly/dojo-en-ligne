pub mod lander;

use crate::lander::*;

fn main() {
    process();
}

fn read_input() -> Option<String> {
    Some("tutu".to_string())
}

pub fn process() {
    let mut module = make_module_lunaire(ALTITUDE_INITIALE);
    while altitude(&module) > 0.0 {
        if let Some(_) = read_input() {
            module = allume_moteur(&module);
        } else {
            module = eteint_moteur(&module);
        };
        println!("{}", altitude(&module));
        module = evolue(&module);
    }
}

#[cfg(test)]
mod test {
    use std::process::Command;

    #[ignore]
    #[test]
    fn moteur_eteint_affiche_altitude() {
        let command = Command::new("cargo")
            .arg("run")
            .output()
            .expect("Ne peut pas lire output");
        assert!(command.status.success());
    }
}
