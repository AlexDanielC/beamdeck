//! Un drum închis prin câteva puncte, parcurs lin. Folosit de mișcările importate și de figurile cu colțuri.

/// Un punct de pe drum: unde ajunge, în cât timp, cât stă acolo.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Punct {
    pub loc: [f64; 2],
    /// Secunde de la punctul precedent până aici.
    pub drum: f64,
    /// Secunde cât rămâne aici.
    pub sta: f64,
}

/// Unde se află pe drum după `t` secunde (de la începutul turei).
/// Prin punctele line trece în curbă; în colțuri (întoarceri mai mari de 60°) frânează și pornește din nou,
/// ca un aparat adevărat, în loc să se întoarcă brusc.
pub fn pozitie(p: &[Punct], t: f64) -> [f64; 2] {
    let n = p.len();
    if n == 0 {
        return [0.0; 2];
    }
    let durata: f64 = p.iter().map(|x| x.drum + x.sta).sum();
    if n == 1 || durata <= 0.0 {
        return p[0].loc;
    }
    let mut t = t.rem_euclid(durata);
    for k in 0..n {
        let (a, b) = ((k + n - 1) % n, k);
        if t < p[b].drum {
            let s = t / p[b].drum;
            let (va, vb) = (viteza(p, a), viteza(p, b));
            let d = p[b].drum;
            let (s2, s3) = (s * s, s * s * s);
            let h = [2.0 * s3 - 3.0 * s2 + 1.0, s3 - 2.0 * s2 + s, -2.0 * s3 + 3.0 * s2, s3 - s2];
            return [0, 1].map(|x| h[0] * p[a].loc[x] + h[1] * d * va[x] + h[2] * p[b].loc[x] + h[3] * d * vb[x]);
        }
        t -= p[b].drum;
        if t < p[b].sta {
            return p[b].loc;
        }
        t -= p[b].sta;
    }
    p[0].loc
}

/// Viteza cu care trece prin punctul `k`; zero în colțuri și unde se oprește.
fn viteza(p: &[Punct], k: usize) -> [f64; 2] {
    let n = p.len();
    let (a, b, c) = (&p[(k + n - 1) % n], &p[k], &p[(k + 1) % n]);
    let intra = [b.loc[0] - a.loc[0], b.loc[1] - a.loc[1]];
    let iese = [c.loc[0] - b.loc[0], c.loc[1] - b.loc[1]];
    let lung = |v: [f64; 2]| v[0].hypot(v[1]);
    let timp = b.drum + c.drum;
    if b.sta > 0.0 || timp <= 0.0 || lung(intra) < 1e-6 || lung(iese) < 1e-6 {
        return [0.0; 2];
    }
    let cos = (intra[0] * iese[0] + intra[1] * iese[1]) / (lung(intra) * lung(iese));
    if cos < 0.5 {
        return [0.0; 2];
    }
    [(c.loc[0] - a.loc[0]) / timp, (c.loc[1] - a.loc[1]) / timp]
}

/// Puncte la distanțe egale în timp, fără opriri: pentru figurile desenate de BeamDeck.
pub fn egal(puncte: &[[f64; 2]]) -> Vec<Punct> {
    puncte.iter().map(|&loc| Punct { loc, drum: 1.0, sta: 0.0 }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trece_prin_puncte_si_se_inchide() {
        let p = egal(&[[0.0, 1.0], [1.0, 0.0], [0.0, -1.0], [-1.0, 0.0]]);
        for (k, x) in p.iter().enumerate() {
            let a = pozitie(&p, k as f64 + 1.0);
            assert!((a[0] - x.loc[0]).abs() < 1e-9 && (a[1] - x.loc[1]).abs() < 1e-9, "{a:?}");
        }
        let (a, b) = (pozitie(&p, 0.0), pozitie(&p, 4.0 - 1e-9));
        assert!((a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6);
    }

    #[test]
    fn opreste_unde_trebuie() {
        let p = vec![
            Punct { loc: [0.0, 0.0], drum: 1.0, sta: 2.0 },
            Punct { loc: [10.0, 0.0], drum: 1.0, sta: 0.0 },
        ];
        // Stă 2 secunde în primul punct, apoi pleacă lin.
        assert_eq!(pozitie(&p, 1.5), [0.0, 0.0]);
        assert!(pozitie(&p, 3.05)[0] < 0.2);
        assert_eq!(pozitie(&p, 4.0), [10.0, 0.0]);
    }
}
