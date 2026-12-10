pub const G_LUNAIRE: f64 = 0.5;
pub const ALTITUDE_INITIALE: Altitude = 50.0;
pub const CARBURANT_INITIAL: f64 = 20.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EtatMoteur {
    MoteurAllume,
    MoteurEteint,
}

impl EtatMoteur {
    fn consommation(&self) -> f64 {
        match self {
            EtatMoteur::MoteurEteint => 0.0,
            EtatMoteur::MoteurAllume => 1.0,
        }
    }

    fn poussee(&self) -> f64 {
        match self {
            EtatMoteur::MoteurEteint => 0.0,
            EtatMoteur::MoteurAllume => 1.0,
        }
    }
}

pub type Altitude = f64;
pub type Carburant = f64;

pub struct ModuleLunaire {
    altitude: Altitude,
    etat_moteur: EtatMoteur,
    carburant: Carburant,
    vitesse: f64,
}

pub fn make_module_lunaire(altitude_initiale: Altitude) -> ModuleLunaire {
    ModuleLunaire {
        altitude: altitude_initiale,
        etat_moteur: EtatMoteur::MoteurEteint,
        carburant: CARBURANT_INITIAL,
        vitesse: 0.0,
    }
}

pub fn altitude(module: &ModuleLunaire) -> Altitude {
    module.altitude
}

pub fn carburant(module: &ModuleLunaire) -> f64 {
    module.carburant
}

pub fn evolue(module: &ModuleLunaire) -> ModuleLunaire {
    let acceleration = module.etat_moteur.poussee() - G_LUNAIRE;
    let vitesse = module.vitesse + acceleration;
    let altitude = module.altitude + vitesse;
    let carburant = module.carburant - module.etat_moteur.consommation();
    ModuleLunaire {
        altitude,
        vitesse,
        carburant,
        ..*module
    }
}

pub fn allume_moteur(module: &ModuleLunaire) -> ModuleLunaire {
    ModuleLunaire {
        etat_moteur: EtatMoteur::MoteurAllume,
        ..*module
    }
}

pub fn eteint_moteur(module: &ModuleLunaire) -> ModuleLunaire {
    ModuleLunaire {
        etat_moteur: EtatMoteur::MoteurEteint,
        ..*module
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn applique(commandes: Vec<for<'a> fn(&'a ModuleLunaire) -> ModuleLunaire>) -> ModuleLunaire {
        let initial = make_module_lunaire(ALTITUDE_INITIALE);
        commandes.iter().fold(initial, |acc, f| f(&acc))
    }

    #[test]
    fn moteur_est_initialement_eteint() {
        let module = make_module_lunaire(ALTITUDE_INITIALE);
        assert_eq!(EtatMoteur::MoteurEteint, module.etat_moteur);
    }

    mod vitesse {
        use super::*;

        #[test]
        fn initialement_la_vitesse_est_nulle() {
            let module = make_module_lunaire(ALTITUDE_INITIALE);
            assert_eq!(0.0, module.vitesse)
        }
    }

    mod altitude {
        use super::*;

        #[test]
        fn altitude_initiale_est_50_kilometres() {
            let module = make_module_lunaire(ALTITUDE_INITIALE);
            assert_eq!(ALTITUDE_INITIALE, altitude(&module));
        }

        #[test]
        fn premier_pas_de_temps_avec_moteur_allume() {
            let module_v1 = make_module_lunaire(ALTITUDE_INITIALE);
            let module_v2 = allume_moteur(&module_v1);
            let module_v3 = evolue(&module_v2);
            assert_eq!(50.5, altitude(&module_v3));
        }

        #[test]
        fn premier_pas_de_temps_avec_moteur_eteint() {
            let module_v1 = make_module_lunaire(ALTITUDE_INITIALE);
            let module_v2 = evolue(&module_v1);
            assert_eq!(49.5, altitude(&module_v2));
        }

        #[test]
        fn trois_pas_de_temps_avec_moteur_eteint() {
            let module = applique(vec![evolue, evolue, evolue]);
            assert_eq!(47.0, altitude(&module));
        }

        #[test]
        fn trois_pas_de_temps_avec_moteur_allume() {
            let module = applique(vec![allume_moteur, evolue, evolue, evolue]);
            assert_eq!(53.0, altitude(&module));
        }

        #[test]
        fn quatre_pas_de_temps_avec_moteur_allume_puis_eteint() {
            let module = applique(vec![allume_moteur, eteint_moteur, evolue]);
            assert_eq!(49.5, altitude(&module));
        }
    }

    mod carburant {
        use super::*;

        #[test]
        fn module_a_le_plein_de_carburant_au_depart() {
            let module = make_module_lunaire(ALTITUDE_INITIALE);
            assert_eq!(CARBURANT_INITIAL, carburant(&module));
        }

        #[test]
        fn apres_evolution_moteur_allume_carburant_diminue() {
            let module = applique(vec![allume_moteur, evolue]);
            assert_eq!(CARBURANT_INITIAL - 1.0, carburant(&module));
        }

        #[test]
        fn apres_evolution_moteur_eteint_carburant_diminue_pas() {
            let module = applique(vec![eteint_moteur, evolue]);
            assert_eq!(CARBURANT_INITIAL, carburant(&module));
        }
    }
}
