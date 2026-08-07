use crate::{
    board::{BitBoard, Board, EnPassant, File, Indice, Rank, Side, Square},
    ensure, eval,
    zobrist::ZOBRIST,
};

pub fn parse_fen(s: &str) -> Result<Board, String> {
    let parts: [&str; 6] = s
        .split_whitespace()
        .collect::<Vec<&str>>()
        .try_into()
        .map_err(|_| "FEN must have 6 parts".to_string())?;

    let ranks: [&str; 8] = parts[0]
        .split('/')
        .collect::<Vec<&str>>()
        .try_into()
        .map_err(|_| {
            format!(
                "FEN must have 8 ranks, got {}: {}",
                parts[0].split('/').count(),
                parts[0]
            )
        })?;

    let mut board = Board::empty();

    for (rank_count, rank) in ranks.iter().enumerate() {
        let mut file_count = 0;
        for c in rank.chars() {
            if let Some(digit) = c.to_digit(10) {
                file_count += digit;
            } else {
                let piece = match c {
                    'p' | 'P' => crate::board::Piece::Pawn,
                    'n' | 'N' => crate::board::Piece::Knight,
                    'b' | 'B' => crate::board::Piece::Bishop,
                    'r' | 'R' => crate::board::Piece::Rook,
                    'q' | 'Q' => crate::board::Piece::Queen,
                    'k' | 'K' => crate::board::Piece::King,
                    _ => return Err(format!("Invalid piece character: {}", c)),
                };
                let side = if c.is_uppercase() {
                    crate::board::Side::White
                } else {
                    crate::board::Side::Black
                };

                board.board[side][piece] |= BitBoard::from(Indice::from(Square::new(
                    File::new(file_count as u8)
                        .ok_or_else(|| format!("Invalid file: {}", file_count))?,
                    Rank::new(7 - rank_count as u8)
                        .ok_or_else(|| format!("Invalid rank: {}", 7 - rank_count as u8))?,
                )));

                file_count += 1;
            }
        }

        ensure!(file_count == 8, "Each rank must have 8 files");
    }

    board.side = match parts[1] {
        "w" => crate::board::Side::White,
        "b" => crate::board::Side::Black,
        _ => return Err(format!("Invalid side to move: {}", parts[1])),
    };

    // Parse castling rights
    if parts[2] != "-" {
        for c in parts[2].chars() {
            match c {
                'K' => board.short_castle_available[0] = true,
                'Q' => board.long_castle_available[0] = true,
                'k' => board.short_castle_available[1] = true,
                'q' => board.long_castle_available[1] = true,
                _ => return Err(format!("Invalid castling right: {}", c)),
            }
        }
    }

    // Parse en passant square
    if parts[3] != "-" {
        let file_rank: [char; 2] =
            parts[3]
                .chars()
                .collect::<Vec<char>>()
                .try_into()
                .map_err(|_| {
                    format!(
                        "Invalid en passant square: {} (must be 2 characters)",
                        parts[3]
                    )
                })?;

        let file = File::new(file_rank[0] as u8 - b'a')
            .ok_or_else(|| format!("Invalid en passant file: {}", file_rank[0]))?;

        let rank = Rank::new(file_rank[1] as u8 - b'1')
            .ok_or_else(|| format!("Invalid en passant rank: {}", file_rank[1]))?;

        let ep_target = BitBoard::from(Indice::from(Square::new(file, rank)));
        let ep_source = if board.side == Side::White {
            ep_target.shift_backward(Side::White)
        } else {
            ep_target.shift_backward(Side::Black)
        };
        let ep_source = (ep_source.shift_east()
            & board.board[board.side][crate::board::Piece::Pawn])
            | (ep_source.shift_west() & board.board[board.side][crate::board::Piece::Pawn]);

        board.en_passant = EnPassant {
            capturer: ep_source,
            target: ep_target,
        };
    }

    // Parse halfmove clock
    board.halfmove_clock = parts[4]
        .parse()
        .map_err(|_| format!("Invalid halfmove clock: {}", parts[4]))?;

    // Parse fullmove number
    board.fullmove_number = parts[5]
        .parse()
        .map_err(|_| format!("Invalid fullmove number: {}", parts[5]))?;

    board.hash = ZOBRIST.hash_from_scratch(&board);

    board.psqt = eval::apply(&board);

    Ok(board)
}

pub fn print_fen(board: &Board) -> String {
    let mut fen = String::new();
    for rank in (0..8).rev() {
        let mut empty_count = 0;
        for file in 0..8 {
            let square = Square::new(File::new(file).unwrap(), Rank::new(rank).unwrap());
            let indice = Indice::from(square);
            let piece = board.maybe_piece_at(indice);
            if let Some((piece, side)) = piece {
                if empty_count > 0 {
                    fen.push_str(&empty_count.to_string());
                    empty_count = 0;
                }
                let c = match piece {
                    crate::board::Piece::Pawn => 'p',
                    crate::board::Piece::Knight => 'n',
                    crate::board::Piece::Bishop => 'b',
                    crate::board::Piece::Rook => 'r',
                    crate::board::Piece::Queen => 'q',
                    crate::board::Piece::King => 'k',
                };

                let c = if side == crate::board::Side::White {
                    c.to_ascii_uppercase()
                } else {
                    c
                };
                fen.push(c);
            } else {
                empty_count += 1;
            }
        }

        if empty_count > 0 {
            fen.push_str(&empty_count.to_string());
        }
        if rank > 0 {
            fen.push('/');
        }
    }

    if board.side == crate::board::Side::White {
        fen.push_str(" w");
    } else {
        fen.push_str(" b");
    }

    if board.short_castle_available[0]
        || board.long_castle_available[0]
        || board.short_castle_available[1]
        || board.long_castle_available[1]
    {
        fen.push(' ');
    } else {
        fen.push_str(" -");
    }

    if board.short_castle_available[0] {
        fen.push('K');
    }
    if board.long_castle_available[0] {
        fen.push('Q');
    }
    if board.short_castle_available[1] {
        fen.push('k');
    }
    if board.long_castle_available[1] {
        fen.push('q');
    }

    // `.1` is the ep TARGET square (the skipped square); `.0` is the set of
    // pawns able to capture — possibly two of them, so never sole() it here.
    if board.en_passant.target.0 != 0 {
        let ep_square = Square::from(board.en_passant.target.sole());
        let file = ep_square.file();
        let rank = ep_square.rank();
        fen.push(' ');
        fen.push(file.into());
        fen.push(rank.into());
    } else {
        fen.push_str(" -");
    }

    fen.push_str(&format!(
        " {} {}",
        board.halfmove_clock, board.fullmove_number
    ));

    fen
}

#[cfg(test)]
mod tests {
    use super::*;

    const POSITIONS: &[&str] = &[
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        "r2q1rk1/pP1p2pp/Q4n2/bbp1p3/Np6/1B3NBn/pPPP1PPP/R3K2R b KQ - 0 1",
        "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
        "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
    ];

    #[test]
    fn test_parse_fen() {
        for fen in POSITIONS {
            let board = parse_fen(fen).expect("Failed to parse FEN");
            let printed_fen = print_fen(&board);
            assert_eq!(printed_fen, *fen, "FEN mismatch for input: {}", fen);
        }
    }

    #[test]
    fn parse_fen_matches_initial() {
        assert_eq!(
            parse_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap(),
            Board::initial(),
        );
    }
}
