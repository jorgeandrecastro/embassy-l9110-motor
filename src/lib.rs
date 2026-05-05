// Copyright (C) 2026 Jorge Andre Castro
// GPL-2.0-or-later

//! # embassy-l9110-motor
//!
//! Driver asynchrone et `no_std` pour le module de contrôle de moteur double pont en H L9110.
//! Développé pour l'écosystème Embassy, il prend en charge le pilotage bidirectionnel 
//! de moteurs à courant continu (DC) ou de ventilateurs sur architecture RP2040/RP2350.

#![no_std]
#![forbid(unsafe_code)]

pub mod error;

use error::MotorError;
use embassy_rp::pwm::Pwm;

/// Représente le sens de rotation physique du moteur connecté.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Direction {
    /// Marche avant (IA reçoit le PWM, IB est mis à la masse)
    Forward,
    /// Marche arrière (IB reçoit le PWM, IA est mis à la masse)
    Reverse,
}

/// Contrôleur matériel pour une puce L9110 utilisant deux sorties PWM matérielles.
pub struct L9110Motor<'d> {
    pwm_ia: Pwm<'d>,
    pwm_ib: Pwm<'d>,
    max_top: u16,
}

impl<'d> L9110Motor<'d> {
    /// Crée et initialise une nouvelle instance de contrôle pour un moteur L9110.
    ///
    /// # Paramètres
    /// * `pwm_ia` - Périphérique PWM configuré pour la broche IA (Entrée de contrôle A).
    /// * `pwm_ib` - Périphérique PWM configuré pour la broche IB (Entrée de contrôle B).
    /// * `max_top` - La valeur de résolution maximale du compteur PWM (`top` dans la config).
    ///
    /// Par mesure de sécurité absolue pour le robot, le moteur est forcé à l'arrêt complet
    /// dès l'appel à ce constructeur.
    pub fn new(pwm_ia: Pwm<'d>, pwm_ib: Pwm<'d>, max_top: u16) -> Self {
        let mut motor = Self {
            pwm_ia,
            pwm_ib,
            max_top,
        };
        motor.stop();
        motor
    }

    /// Ajuste dynamiquement la vitesse et la direction du moteur.
    ///
    /// # Paramètres
    /// * `speed` : Flottant de `0.0` (moteur libre / 0% de puissance) à `1.0` (puissance maximale / 100%).
    /// * `dir` : Direction souhaitée (`Direction::Forward` ou `Direction::Reverse`).
    ///
    /// # Erreurs
    /// Retourne `Err(MotorError::InvalidSpeed)` si la vitesse sort de l'intervalle [0.0, 1.0].
    pub fn set_speed(&mut self, speed: f32, dir: Direction) -> Result<(), MotorError> {
        if !(0.0..=1.0).contains(&speed) {
            return Err(MotorError::InvalidSpeed);
        }

        // Calcul de la valeur de comparaison (Duty Cycle) selon la résolution matérielle définie
        let duty = (speed * self.max_top as f32) as u16;

        // Configuration pour la broche active (génère le signal PWM alterné)
        let mut config_active = embassy_rp::pwm::Config::default();
        config_active.top = self.max_top;
        config_active.compare_a = duty;
        config_active.compare_b = duty;

        // Configuration pour la broche passive (forcée à 0V constant / Masse)
        let mut config_passive = embassy_rp::pwm::Config::default();
        config_passive.top = self.max_top;
        config_passive.compare_a = 0;
        config_passive.compare_b = 0;

        match dir {
            Direction::Forward => {
                // Pour avancer : IB doit être à la masse (0V), IA reçoit les impulsions PWM
                self.pwm_ib.set_config(&config_passive);
                self.pwm_ia.set_config(&config_active);
            }
            Direction::Reverse => {
                // Pour reculer : IA doit être à la masse (0V), IB reçoit les impulsions PWM
                self.pwm_ia.set_config(&config_passive);
                self.pwm_ib.set_config(&config_active);
            }
        }

        Ok(())
    }

    /// Coupe immédiatement l'alimentation du moteur.
    /// Les deux broches IA et IB sont forcées à l'état bas (0V), ce qui applique 
    /// un effet de freinage électronique passif sur le rotor.
    pub fn stop(&mut self) {
        let mut config_stop = embassy_rp::pwm::Config::default();
        config_stop.top = self.max_top;
        config_stop.compare_a = 0;
        config_stop.compare_b = 0;

        self.pwm_ia.set_config(&config_stop);
        self.pwm_ib.set_config(&config_stop);
    }
}