//! Nome automático de worktree no modo rápido (`03` §2.1): `<adjetivo>-<animal>`.
//!
//! Puro de propósito: a mesma seed devolve o mesmo nome, então dá para testar e para reservar
//! nomes em criação paralela.

const ADJECTIVES: &[&str] = &[
    "amber", "brave", "calm", "clever", "coral", "eager", "fancy", "gentle", "happy", "hollow",
    "icy", "jolly", "keen", "lively", "merry", "noble", "polite", "quick", "safe", "silent",
];

const ANIMALS: &[&str] = &[
    "ant", "bee", "crab", "dove", "eel", "fox", "gecko", "hare", "ibis", "jay", "koi", "lynx",
    "moth", "newt", "otter", "panda", "quail", "robin", "swift", "tapir",
];

/// Gera um nome `<adjetivo>-<animal>` a partir da seed.
pub fn worktree_name(seed: u64) -> String {
    let mut state = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    state ^= state >> 33;
    state = state.wrapping_mul(0xff51_afd7_ed55_8ccd);
    state ^= state >> 33;

    let adjective = ADJECTIVES[(state % ADJECTIVES.len() as u64) as usize];
    let animal = ANIMALS[((state / ADJECTIVES.len() as u64) % ANIMALS.len() as u64) as usize];

    format!("{adjective}-{animal}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nome_tem_o_formato_adjetivo_animal() {
        let name = worktree_name(42);
        let (adjective, animal) = name.split_once('-').expect("formato <adjetivo>-<animal>");

        assert!(ADJECTIVES.contains(&adjective));
        assert!(ANIMALS.contains(&animal));
    }

    #[test]
    fn mesma_seed_mesmo_nome_e_seeds_vizinhas_diferem() {
        assert_eq!(worktree_name(1), worktree_name(1));
        assert_ne!(worktree_name(1), worktree_name(2));
    }
}
