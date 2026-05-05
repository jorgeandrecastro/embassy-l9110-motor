// Copyright (C) 2026 Jorge Andre Castro
// GPL-2.0-or-later

//! # Gestion des Erreurs du Driver L9110
//!
//! Ce module définit les types d'erreurs spécifiques aux défaillances 
//! ou aux mauvais paramétrages lors du pilotage du pont en H.

/// Erreurs possibles lors de la manipulation du moteur L9110.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum MotorError {
    /// La vitesse fournie est invalide. 
    /// Elle doit être un flottant impérativement compris entre 0.0 (arrêt) et 1.0 (maximum).
    InvalidSpeed,
}