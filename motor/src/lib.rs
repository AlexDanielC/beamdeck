//! Motorul BeamDeck: ține starea luminilor și calculează semnalul DMX.
//! Nu știe nimic despre fereastră, deci poate fi testat singur.

mod eveniment;
mod jocuri;
mod miscare;
mod motor;
mod profil;

pub use eveniment::{Eveniment, Montaj, Zona};
pub use jocuri::{FelCulori, FelLumini, JocCulori, JocLumini, Jocuri};
pub use miscare::{Fel, Miscare, Reglaje};
pub use motor::{Motor, Schimbare, Stare, StareAparat, CADRE_PE_SECUNDA};
pub use profil::{Culoare, Harta, Profil};

/// Un univers DMX complet.
pub type Cadru = [u8; 512];
