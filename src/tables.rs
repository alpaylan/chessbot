use std::sync::LazyLock;

use crate::board::{BitBoard, Direction, Indice};

pub(crate) struct Tables {
    pub(crate) rays: [[BitBoard; 64]; 8],
    pub(crate) between: [[BitBoard; 64]; 64],
    pub(crate) line: [[BitBoard; 64]; 64],
    pub(crate) knight: [BitBoard; 64],
    pub(crate) king: [BitBoard; 64],
    pub(crate) pawn_attacks: [[BitBoard; 64]; 2],
}

pub(crate) static TABLES: LazyLock<Tables> = LazyLock::new(Tables::generate);

impl Tables {
    fn generate() -> Self {
        let rays = Self::ray_maps();
        let between = Self::between_map();
        let line = Self::line_map();
        let knight = Self::knight_maps();
        let king = Self::king_maps();
        let pawn_attacks = Self::pawn_attack_maps();
        Tables {
            rays,
            between,
            line,
            knight,
            king,
            pawn_attacks,
        }
    }

    fn ray_maps() -> [[BitBoard; 64]; 8] {
        let mut maps = [[BitBoard(0); 64]; 8];
        for dir in 0..8 {
            for square in 0..64 {
                let mut ray = BitBoard(0);
                let mut current = BitBoard(1u64 << square);
                loop {
                    current = match dir {
                        0 => current.shift_north(),
                        1 => current.shift_south(),
                        2 => current.shift_east(),
                        3 => current.shift_west(),
                        4 => current.shift_northeast(),
                        5 => current.shift_northwest(),
                        6 => current.shift_southeast(),
                        7 => current.shift_southwest(),
                        _ => unreachable!(),
                    };
                    if current.0 == 0 {
                        break;
                    }
                    ray.0 |= current.0;
                }
                maps[dir][square] = ray;
            }
        }
        maps
    }

    fn between_map() -> [[BitBoard; 64]; 64] {
        let mut maps = [[BitBoard(0); 64]; 64];
        for from in 0..64 {
            for to in 0..64 {
                if from == to {
                    continue;
                }
                if let Some(dir) =
                    Direction::between(Indice::new(from as u8), Indice::new(to as u8))
                {
                    let mut ray = BitBoard(0);
                    let mut current = BitBoard(1u64 << from);
                    loop {
                        current = match dir {
                            Direction::North => current.shift_north(),
                            Direction::South => current.shift_south(),
                            Direction::East => current.shift_east(),
                            Direction::West => current.shift_west(),
                            Direction::Northeast => current.shift_northeast(),
                            Direction::Northwest => current.shift_northwest(),
                            Direction::Southeast => current.shift_southeast(),
                            Direction::Southwest => current.shift_southwest(),
                        };
                        if current.0 == 0 || (current & BitBoard(1u64 << to)).0 != 0 {
                            break;
                        }
                        ray.0 |= current.0;
                    }
                    maps[from][to] = ray;
                }
            }
        }
        maps
    }

    fn line_map() -> [[BitBoard; 64]; 64] {
        let mut maps = [[BitBoard(0); 64]; 64];
        for from in 0..64 {
            for to in 0..64 {
                if from == to {
                    continue;
                }
                if let Some(dir) =
                    Direction::between(Indice::new(from as u8), Indice::new(to as u8))
                {
                    let mut ray = BitBoard(0);
                    let mut current = BitBoard(1u64 << from);
                    loop {
                        current = match dir {
                            Direction::North => current.shift_north(),
                            Direction::South => current.shift_south(),
                            Direction::East => current.shift_east(),
                            Direction::West => current.shift_west(),
                            Direction::Northeast => current.shift_northeast(),
                            Direction::Northwest => current.shift_northwest(),
                            Direction::Southeast => current.shift_southeast(),
                            Direction::Southwest => current.shift_southwest(),
                        };
                        if current.0 == 0 {
                            break;
                        }
                        ray.0 |= current.0;
                    }
                    let mut current = BitBoard(1u64 << to);
                    loop {
                        current = match dir {
                            Direction::North => current.shift_south(),
                            Direction::South => current.shift_north(),
                            Direction::East => current.shift_west(),
                            Direction::West => current.shift_east(),
                            Direction::Northeast => current.shift_southwest(),
                            Direction::Northwest => current.shift_southeast(),
                            Direction::Southeast => current.shift_northwest(),
                            Direction::Southwest => current.shift_northeast(),
                        };
                        if current.0 == 0 {
                            break;
                        }
                        ray.0 |= current.0;
                    }
                    maps[from][to] = ray | BitBoard(1u64 << from) | BitBoard(1u64 << to);
                }
            }
        }
        maps
    }

    // Leaper tables are built by composing single-step BitBoard shifts: each
    // step masks off file wraps and drops bits shifted past rank 1/8, so board
    // edges are handled by construction (unlike Indice arithmetic, which wraps
    // files and underflows u8).
    fn knight_maps() -> [BitBoard; 64] {
        let mut maps = [BitBoard(0); 64];
        for square in 0..64 {
            let bb = BitBoard(1u64 << square);
            maps[square] = bb.shift_north().shift_north().shift_east()
                | bb.shift_north().shift_north().shift_west()
                | bb.shift_south().shift_south().shift_east()
                | bb.shift_south().shift_south().shift_west()
                | bb.shift_east().shift_east().shift_north()
                | bb.shift_east().shift_east().shift_south()
                | bb.shift_west().shift_west().shift_north()
                | bb.shift_west().shift_west().shift_south();
        }
        maps
    }

    fn king_maps() -> [BitBoard; 64] {
        let mut maps = [BitBoard(0); 64];
        for square in 0..64 {
            let bb = BitBoard(1u64 << square);
            maps[square] = bb.shift_north()
                | bb.shift_south()
                | bb.shift_east()
                | bb.shift_west()
                | bb.shift_northeast()
                | bb.shift_northwest()
                | bb.shift_southeast()
                | bb.shift_southwest();
        }
        maps
    }

    fn pawn_attack_maps() -> [[BitBoard; 64]; 2] {
        let mut maps = [[BitBoard(0); 64]; 2];
        for square in 0..64 {
            let bb = BitBoard(1u64 << square);
            maps[0][square] = bb.shift_northeast() | bb.shift_northwest();
            maps[1][square] = bb.shift_southeast() | bb.shift_southwest();
        }
        maps
    }
}

#[cfg(test)]
mod map_tests {
    use crate::board::Square;

    use super::*;
    #[test]
    fn test_ray_map() {
        let square = Square::D4;
        let square_index = Indice::from(square);
        let ray = TABLES.rays[Direction::West as usize][usize::from(square_index)].clone();
        let expected_ray: BitBoard = vec![Square::C4, Square::B4, Square::A4].into();
        assert_eq!(ray, expected_ray);
        let ray = TABLES.rays[Direction::Northeast as usize][usize::from(square_index)].clone();
        let expected_ray: BitBoard = vec![Square::E5, Square::F6, Square::G7, Square::H8].into();
        assert_eq!(ray, expected_ray);
        let ray = TABLES.rays[Direction::South as usize][usize::from(square_index)].clone();
        let expected_ray: BitBoard = vec![Square::D3, Square::D2, Square::D1].into();
        assert_eq!(ray, expected_ray);
        let ray = TABLES.rays[Direction::Southwest as usize][usize::from(square_index)].clone();
        let expected_ray: BitBoard = vec![Square::C3, Square::B2, Square::A1].into();
        assert_eq!(ray, expected_ray);
        let square = Square::H8;
        let square_index = Indice::from(square);
        let ray = TABLES.rays[Direction::Southwest as usize][usize::from(square_index)].clone();
        let expected_ray: BitBoard = vec![
            Square::G7,
            Square::F6,
            Square::E5,
            Square::D4,
            Square::C3,
            Square::B2,
            Square::A1,
        ]
        .into();
        assert_eq!(ray, expected_ray);
        let square = Square::A1;
        let square_index = Indice::from(square);
        let ray = TABLES.rays[Direction::Northeast as usize][usize::from(square_index)].clone();
        let expected_ray: BitBoard = vec![
            Square::B2,
            Square::C3,
            Square::D4,
            Square::E5,
            Square::F6,
            Square::G7,
            Square::H8,
        ]
        .into();
        assert_eq!(ray, expected_ray);
    }

    #[test]
    fn test_between_map() {
        let square1 = Square::D4;
        let square2 = Square::D7;
        let square1_index = Indice::from(square1);
        let square2_index = Indice::from(square2);
        let between =
            TABLES.between[usize::from(square1_index)][usize::from(square2_index)].clone();
        let expected_between: BitBoard = vec![Square::D5, Square::D6].into();
        assert_eq!(between, expected_between);

        let square1 = Square::A1;
        let square2 = Square::H8;
        let square1_index = Indice::from(square1);
        let square2_index = Indice::from(square2);
        let between =
            TABLES.between[usize::from(square1_index)][usize::from(square2_index)].clone();
        let expected_between: BitBoard = vec![
            Square::B2,
            Square::C3,
            Square::D4,
            Square::E5,
            Square::F6,
            Square::G7,
        ]
        .into();
        assert_eq!(between, expected_between);

        let square1 = Square::H1;
        let square2 = Square::A8;
        let square1_index = Indice::from(square1);
        let square2_index = Indice::from(square2);
        let between =
            TABLES.between[usize::from(square1_index)][usize::from(square2_index)].clone();
        let expected_between: BitBoard = vec![
            Square::G2,
            Square::F3,
            Square::E4,
            Square::D5,
            Square::C6,
            Square::B7,
        ]
        .into();
        assert_eq!(between, expected_between);

        let square1 = Square::A1;
        let square2 = Square::A1;
        let square1_index = Indice::from(square1);
        let square2_index = Indice::from(square2);
        let between =
            TABLES.between[usize::from(square1_index)][usize::from(square2_index)].clone();
        let expected_between: BitBoard = BitBoard(0);
        assert_eq!(between, expected_between);

        let square1 = Square::A1;
        let square2 = Square::B2;
        let square1_index = Indice::from(square1);
        let square2_index = Indice::from(square2);
        let between =
            TABLES.between[usize::from(square1_index)][usize::from(square2_index)].clone();
        let expected_between: BitBoard = BitBoard(0);
        assert_eq!(between, expected_between);

        let square1 = Square::A1;
        let square2 = Square::C2;
        let square1_index = Indice::from(square1);
        let square2_index = Indice::from(square2);
        let between =
            TABLES.between[usize::from(square1_index)][usize::from(square2_index)].clone();
        let expected_between: BitBoard = BitBoard(0);
        assert_eq!(between, expected_between);
    }

    #[test]
    fn test_line_map() {
        let square1 = Square::D4;
        let square2 = Square::D7;
        let square1_index = Indice::from(square1);
        let square2_index = Indice::from(square2);
        let line = TABLES.line[usize::from(square1_index)][usize::from(square2_index)].clone();
        let expected_line: BitBoard = vec![
            Square::D1,
            Square::D2,
            Square::D3,
            Square::D4,
            Square::D5,
            Square::D6,
            Square::D7,
            Square::D8,
        ]
        .into();
        assert_eq!(line, expected_line);

        let square1 = Square::A1;
        let square2 = Square::H8;
        let square1_index = Indice::from(square1);
        let square2_index = Indice::from(square2);
        let line = TABLES.line[usize::from(square1_index)][usize::from(square2_index)].clone();
        let expected_line: BitBoard = vec![
            Square::A1,
            Square::B2,
            Square::C3,
            Square::D4,
            Square::E5,
            Square::F6,
            Square::G7,
            Square::H8,
        ]
        .into();
        assert_eq!(line, expected_line);

        let square1 = Square::H1;
        let square2 = Square::A8;
        let square1_index = Indice::from(square1);
        let square2_index = Indice::from(square2);
        let line = TABLES.line[usize::from(square1_index)][usize::from(square2_index)].clone();
        let expected_line: BitBoard = vec![
            Square::H1,
            Square::G2,
            Square::F3,
            Square::E4,
            Square::D5,
            Square::C6,
            Square::B7,
            Square::A8,
        ]
        .into();
        assert_eq!(line, expected_line);

        let square1 = Square::A1;
        let square2 = Square::A1;
        let square1_index = Indice::from(square1);
        let square2_index = Indice::from(square2);
        let line = TABLES.line[usize::from(square1_index)][usize::from(square2_index)].clone();
        let expected_line: BitBoard = vec![].into();
        assert_eq!(line, expected_line);
    }
}
