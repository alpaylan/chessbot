use std::fmt::{write, Display};

use crate::board::{HRank, Piece, Square, VRank};

pub enum GameResult {
    Abandoned,
    Tie,
    White,
    Black,
}

#[derive(Clone)]
pub struct Move {
    pub piece: Piece,
    pub to: Square,
    pub from_vrank: Option<VRank>,
    pub from_hrank: Option<HRank>,
    pub capturing: bool,
    pub checking: bool,
    pub promoting: Option<Piece>,
    pub mate: bool,
    pub castle: Option<bool>,
}

impl Display for Move {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(long_castle) = self.castle {
            return if long_castle {
                write!(f, "O-O-O")
            } else {
                write!(f, "O-O")
            };
        }

        match self.piece {
            Piece::None => unreachable!(),
            Piece::Pawn => {}
            Piece::Knight => {
                write!(f, "N")?;
            }
            Piece::Bishop => {
                write!(f, "B")?;
            }
            Piece::Rook => {
                write!(f, "R")?;
            }
            Piece::Queen => {
                write!(f, "Q")?;
            }
            Piece::King => {
                write!(f, "K")?;
            }
        }

        if let Some(vrank) = self.from_vrank {
            write!(f, "{vrank}")?;
        }

        if let Some(hrank) = self.from_hrank {
            write!(f, "{hrank}")?;
        }

        if self.capturing {
            write!(f, "x")?;
        }

        write!(f, "{}", self.to)?;

        if let Some(promoted) = self.promoting {
            write!(f, "={promoted}")?;
        }

        if self.checking {
            write!(f, "+")?;
        }

        if self.mate {
            write!(f, "#")?;
        }

        Ok(())
    }
}

pub struct GameRecord {
    pub moves: Vec<(Move, Move)>,
    pub last_move: Option<Move>,
    pub result: GameResult,
}

pub enum ParseState {
    Move,
    White,
    Black,
}

pub fn parse_move_pgn(s: &str) -> Move {
    let mut parts = s.chars().rev().peekable();

    let mut checking = false;
    let mut mate = false;
    let mut promoting = None;
    let mut capturing = false;
    let mut from_vrank = None;
    let mut from_hrank = None;

    match parts.peek() {
        Some('+') => {
            checking = true;
            parts.next();
        }
        Some('#') => {
            mate = true;
            parts.next();
        }
        None => panic!("Empty moves are prohibited"),
        _ => {}
    }

    match parts.peek() {
        Some('N') => {
            parts.next();
            debug_assert_eq!(parts.next().expect("Promotion requires trailing '='"), '=');
            promoting = Some(Piece::Knight);
        }
        Some('B') => {
            parts.next();
            debug_assert_eq!(parts.next().expect("Promotion requires trailing '='"), '=');
            promoting = Some(Piece::Bishop);
        }
        Some('Q') => {
            parts.next();
            debug_assert_eq!(parts.next().expect("Promotion requires trailing '='"), '=');
            promoting = Some(Piece::Queen);
        }
        Some('R') => {
            parts.next();
            debug_assert_eq!(parts.next().expect("Promotion requires trailing '='"), '=');
            promoting = Some(Piece::Rook);
        }
        Some('O') => {
            let rest: String = parts.collect();

            let long_castle = if rest == "O-O" {
                false
            } else if rest == "O-O-O" {
                true
            } else {
                panic!("Invalid castle with '{rest}', '{s}'")
            };

            let castle = Some(long_castle);
            return Move {
                piece: Piece::King,
                to: Square {
                    v_rank: VRank::A,
                    h_rank: HRank::R1,
                },
                from_hrank: None,
                from_vrank: None,
                capturing: false,
                checking,
                promoting,
                mate,
                castle,
            };
        }
        None => panic!("Empty moves are prohibited"),
        _ => {}
    };

    let h_rank = match parts.next().expect("'to' square must be specified") {
        '1' => HRank::R1,
        '2' => HRank::R2,
        '3' => HRank::R3,
        '4' => HRank::R4,
        '5' => HRank::R5,
        '6' => HRank::R6,
        '7' => HRank::R7,
        '8' => HRank::R8,
        'O' => HRank::R1,
        other => panic!("Invalid move, hrank is '{other}' in '{s}'"),
    };
    let v_rank = match parts.next().expect("'to' square must be specified") {
        'a' => VRank::A,
        'b' => VRank::B,
        'c' => VRank::C,
        'd' => VRank::D,
        'e' => VRank::E,
        'f' => VRank::F,
        'g' => VRank::G,
        'h' => VRank::H,
        other => panic!("Invalid move, vrank is '{other}' in '{s}'"),
    };

    match parts.peek() {
        Some('x') => {
            capturing = true;
            parts.next();
        }
        _ => {}
    };

    let mut piece = match parts.next() {
        None if !capturing => Piece::Pawn,
        Some(v @ 'a'..='h') => {
            from_vrank = Some(match v {
                'a' => VRank::A,
                'b' => VRank::B,
                'c' => VRank::C,
                'd' => VRank::D,
                'e' => VRank::E,
                'f' => VRank::F,
                'g' => VRank::G,
                'h' => VRank::H,
                _ => unreachable!(),
            });
            Piece::Pawn
        }
        Some(h @ '1'..='8') => {
            from_hrank = Some(match h {
                '1' => HRank::R1,
                '2' => HRank::R2,
                '3' => HRank::R3,
                '4' => HRank::R4,
                '5' => HRank::R5,
                '6' => HRank::R6,
                '7' => HRank::R7,
                '8' => HRank::R8,
                _ => unreachable!(),
            });
            Piece::Pawn
        }
        Some('N') => Piece::Knight,
        Some('B') => Piece::Bishop,
        Some('Q') => Piece::Queen,
        Some('R') => Piece::Rook,
        Some('K') => Piece::King,
        Some(other) => panic!("Invalid move, piece is '{other}' in '{s}'"),
        None => panic!("Invalid move, no capturing piece in '{s}'"),
    };

    match parts.next() {
        None => {}
        Some('N') => {
            piece = Piece::Knight;
        }
        Some('B') => {
            piece = Piece::Bishop;
        }
        Some('Q') => {
            piece = Piece::Queen;
        }
        Some('R') => {
            piece = Piece::Rook;
        }
        Some('K') => {
            piece = Piece::King;
        }
        Some(other) => panic!("Invalid move, piece is '{other}' in '{s}'"),
    }

    let to = Square { h_rank, v_rank };

    Move {
        piece,
        to,
        from_hrank,
        from_vrank,
        capturing,
        castle: None,
        checking,
        promoting,
        mate,
    }
}
pub fn parse_pgn(s: &str) -> GameRecord {
    let tokens = s.split(" ");
    let mut token_state = ParseState::Move;
    let mut moves = Vec::new();
    let mut move_ = 0;
    let mut result = GameResult::Abandoned;
    for t in tokens {
        if t == "0-1" {
            result = GameResult::Black;
            break;
        } else if t == "1/2-1/2" {
            result = GameResult::Tie;
            break;
        } else if t == "1-0" {
            result = GameResult::White;
            break;
        }

        match token_state {
            ParseState::Move => {
                let t = t
                    .strip_suffix(".")
                    .expect("Move must be in form '<number>.'");
                let n = t.parse::<u32>().expect("Move must be a number");
                debug_assert_eq!(n, move_ + 1);
                move_ += 1;
                token_state = ParseState::White;
            }
            ParseState::White => {
                let mut move_ = parse_move_pgn(t);
                match move_.castle {
                    Some(true) => {
                        move_.to = "c1".into();
                    }
                    Some(false) => {
                        move_.to = "g1".into();
                    }
                    None => {}
                }
                moves.push(move_);

                token_state = ParseState::Black;
            }
            ParseState::Black => {
                let mut move_ = parse_move_pgn(t);
                match move_.castle {
                    Some(true) => {
                        move_.to = "c8".into();
                    }
                    Some(false) => {
                        move_.to = "g8".into();
                    }
                    None => {}
                }
                moves.push(move_);
                token_state = ParseState::Move;
            }
        }
    }

    let last_move = if moves.len() % 2 == 1 {
        moves.pop()
    } else {
        None
    };
    let moves = moves
        .chunks(2)
        .into_iter()
        .map(|p| (p[0].clone(), p[1].clone()))
        .collect();

    GameRecord {
        moves,
        last_move,
        result,
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use crate::pgn::parse_pgn;

    #[test]
    fn test_parse_samples() {
        let pgns = vec![ "1. e4 c5 2. Nf3 e6 3. Nc3 d5 4. Bb5+ Bd7 5. d3 Bxb5 6. Nxb5 Qa5+ 7. Nc3 d4 8. Bd2 dxc3 9. Bxc3 Qc7 10. d4 Nc6 11. d5 exd5 12. Qxd5 Nf6 13. Qd3 Nb4 14. Bxb4 cxb4 15. O-O-O a5 16. Ng5 Bc5 17. Kb1 g6 18. e5 Ng4 19. e6 Nxf2 20. exf7+ Kf8 21. Ne6+ Kxf7 22. Nxc7 Nxd3 23. Rxd3 Rad8 24. Rf1+ Kg7 25. Ne6+ Kh6 26. Rxd8 1-0"
        , "1. e4 Nf6 2. e5 Nd5 3. Bc4 Nb6 4. Bxf7+ Kxf7 5. Qh5+ g6 6. Qf3+ Kg7 7. e6 dxe6 8. Qc3+ Kg8 9. Nf3 Nc6 10. d3 Nd5 11. Qb3 Bg7 12. Bd2 a5 13. Nc3 Nd4 14. Nxd4 Bxd4 15. O-O Nxc3 16. Bxc3 Bf6 17. Rfe1 Qd5 18. Bxf6 Qxb3 19. axb3 exf6 20. Re3 e5 21. Rf3 Kg7 22. b4 Bg4 23. Rg3 Bf5 24. bxa5 b6 25. a6 Ra7 26. Re3 Rha8 27. d4 Rxa6 28. Rxa6 Rxa6 29. h3 exd4 30. Re7+ Kh6 31. Rxc7 Ra2 32. c4 dxc3 33. bxc3 Rc2 34. Rc4 b5 35. Rb4 Bd3 0-1"
        , "1. e4 e5 2. Nf3 Nc6 3. Bb5 d6 4. Nc3 Bg4 5. d3 h6 6. Be3 a6 7. Ba4 Nf6 8. Qd2 Be7 9. h3 Bxf3 10. gxf3 b5 11. Bb3 Nd4 12. Bd5 Nxf3+ 0-1"
        , "1. e4 e5 2. Nf3 Nc6 3. Bb5 d6 4. Nc3 a6 5. Ba4 Be6 6. d3 h6 7. Be3 Nf6 8. Qd2 Be7 9. O-O Qd7 10. d4 Bg4 11. d5 b5 12. Nxb5 axb5 13. Bxb5 O-O 14. Bxc6 Qd8 15. Bxa8 Qxa8 16. Nh4 Nxe4 17. Qb4 Qxd5 18. f3 Bxh4 19. fxe4 Qe6 20. Qc3 c5 21. Qd3 Bh5 22. a4 Bg6 23. a5 Rd8 24. Qa6 Bxe4 25. Qb6 Qg6 26. Qxd8+ Kh7 27. Rf2 Bxd8 28. g3 Bc6 29. a6 Qe4 30. Rg2 Qxg2# 0-1"
        , "1. d4 d5 2. c4 Nf6 3. cxd5 Qxd5 4. Nc3 Qa5 5. Bd2 e6 6. a3 Nd5 7. Ne4 Qb6 8. b4 Qxd4 9. e3 Qxe4 10. Nf3 Nc6 11. Bb5 Bd7 12. O-O O-O-O 13. Ng5 Qg6 14. Nf3 Bd6 15. Ba4 Ne5 16. Bc2 Nxf3+ 17. Kh1 Qh5 18. Be4 Qxh2# 0-1"
        , "1. e4 e5 2. Nf3 Nc6 3. Bb5 d6 4. Nc3 Nf6 5. d3 Bd7 6. Bg5 Be7 7. Qd2 h6 8. Bh4 a6 9. Ba4 Nxe4 10. dxe4 Bxh4 11. O-O-O Bg5 12. Nxg5 hxg5 13. Ne2 Qf6 14. Ng3 O-O-O 15. Nf5 Bxf5 16. exf5 Nd4 17. Qd3 Nxf5 18. Qc3 Nd4 19. Rd2 Qf4 20. Kb1 Rxh2 21. Rhd1 Rxg2 22. a3 Rxf2 23. Rd3 Ne2 24. Qb3 Rf1 25. Bb5 Rxd1+ 26. Rxd1 axb5 27. Qxb5 Qf3 28. Qa5 Nd4 29. Qa8+ Kd7 30. Qxb7 Qxd1+ 31. Ka2 Nxc2 0-1"];
        for pgn in pgns {
            parse_pgn(pgn);
        }
    }

    #[test]
    fn test_all_games() {
        let mut pgn_file = std::fs::File::open("../games.pgn").unwrap();
        let mut buf = String::new();
        pgn_file.read_to_string(&mut buf).unwrap();
        for line in buf.lines() {
            if line.starts_with("1.") {
                parse_pgn(line);
            }
        }
    }
}
