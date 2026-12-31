//! Motorul BeamDeck: ține starea luminilor și calculează semnalul DMX.
//! Nu știe nimic despre fereastră, deci poate fi testat singur.

mod drum;
mod efecte;
mod eveniment;
mod instalatie;
mod jocuri;
mod licenta;
mod miscare;
mod momente;
mod motor;
mod profil;
mod wash;

pub use eveniment::{Eveniment, Montaj, Zona};
pub use jocuri::{jumatate, FelCulori, FelLumini, JocCulori, JocLumini, Jocuri};
pub use drum::Punct;
pub use efecte::{Efect, PasEfect, Rulare, Secventa, MASURI, PASI_MAX, TEMPO_IMPLICIT};
pub use miscare::{clasice, Fel, Importata, Miscare, Mod, Reglaje, IMPORT};
pub use momente::{Moment, MOMENTE_MAX};
pub use motor::{Motor, Schimbare, Stare, StareAparat, CADRE_PE_SECUNDA, POZITII_FIXE, strobo_lent};
pub use profil::{Culoare, Harta, Profil, TipAparat};
pub use instalatie::{Configuratie, DespreGrup, GrupSalvat, Instalatie, LocAparat, StareInstalatie};
pub use licenta::{acelasi_cod, verifica as verifica_licenta, DespreLicenta, Licenta, CHEIE_PUBLICA};
pub use wash::{din_hex, ProfilWash, Ritm, StareWash, WASH_MAX};

/// Un univers DMX complet.
pub type Cadru = [u8; 512];
