use crate::chessembly::Position;

use super::DeltaPosition;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Behavior<'a> {
    TakeMove(DeltaPosition),
    Take(DeltaPosition),
    Repeat(i8),
    Move(DeltaPosition),
    Catch(DeltaPosition),
    Shift(DeltaPosition),
    Anchor(DeltaPosition),
    Peek(DeltaPosition),
    Observe(DeltaPosition),
    While,
    Jump(DeltaPosition),
    Do,
    Bound(DeltaPosition),
    Edge(DeltaPosition),
    EdgeTop(DeltaPosition),
    EdgeLeft(DeltaPosition),
    EdgeRight(DeltaPosition),
    EdgeBottom(DeltaPosition),
    Corner(DeltaPosition),
    CornerTopLeft(DeltaPosition),
    CornerTopRight(DeltaPosition),
    CornerBottomLeft(DeltaPosition),
    CornerBottomRight(DeltaPosition),
    Not,
    Jmp(u8),
    Jne(u8),
    BlockOpen,
    BlockClose,

    ThenPlus,
    ThenBar,

    Label(u8),
    End,
    Danger(DeltaPosition),
    Check,
    Enemy(DeltaPosition),
    Friendly(DeltaPosition),
    PieceOn((&'a str, DeltaPosition)),
    ColorOn((&'a str, DeltaPosition)),
    PlaceMove((&'a str, DeltaPosition)),
    PlaceStay((&'a str, DeltaPosition)),
    SetState((&'a str, u8)),
    IfState((&'a str, u8)),
    Transition(&'a str),
    Piece(&'a str),
    Color(&'a str),
    
    Write(u8),
    Read(u8),
    ReadAnd(u8),
    ReadOr(u8),
    ReadXor(u8),

    WriteAnchor(u8),
    ReadAnchor(u8),

    AbsoulteX(u8),
    AbsoulteY(u8),
    Absoulte(Position),
    
    True,
    False
}

pub type BehaviorChain<'a> = Vec<Behavior<'a>>;

impl<'a> Behavior<'a> {
    pub fn from_str(fragment: &'a str) -> Behavior<'a> {
        if fragment.starts_with("end") {
            return Behavior::End;
        } else if fragment.starts_with("while") {
            return Behavior::While;
        } else if fragment.starts_with("do") {
            return Behavior::Do;
        } else if fragment.starts_with("not") {
            return Behavior::Not;
        } else if fragment.starts_with("true") {
            return Behavior::True;
        } else if fragment.starts_with("false") {
            return Behavior::False;
        } else if fragment.starts_with("check") {
            return Behavior::Check;
        } else if fragment == "transition" {
            return Behavior::Transition("");
        } else if fragment.starts_with("}") {
            return Behavior::BlockClose;
        } else if fragment.starts_with("{") {
            return Behavior::BlockOpen;
        } else if fragment.starts_with("+") {
            return Behavior::ThenPlus;
        } else if fragment.starts_with("|") {
            return Behavior::ThenBar;
        }
        let fs1 = fragment.split_once('(');
        if fs1.is_none() {
            return Behavior::End;
        }
        let (cmd, pwr) = fs1.unwrap();
        let fs2 = pwr.split_once(')');
        if fs2.is_none() {
            return Behavior::End;
        }
        let (params, _) = fs2.unwrap();
        let params_vec: Vec<&str> = params.split(',').map(|x| x.trim()).collect();

        if cmd == "label" {
            return Behavior::Label(
                params_vec
                    .get(0)
                    .map(|s| s.parse::<u8>().unwrap_or(0))
                    .unwrap_or(0),
            );
        } else if cmd == "jmp" {
            return Behavior::Jmp(
                params_vec
                    .get(0)
                    .map(|s| s.parse::<u8>().unwrap_or(0))
                    .unwrap_or(0),
            );
        } else if cmd == "read" {
            return Behavior::Read(
                params_vec
                    .get(0)
                    .map(|s| s.parse::<u8>().unwrap_or(0))
                    .unwrap_or(0),
            );
        } else if cmd == "read-and" {
            return Behavior::ReadAnd(
                params_vec
                    .get(0)
                    .map(|s| s.parse::<u8>().unwrap_or(0))
                    .unwrap_or(0),
            );
        } else if cmd == "read-or" {
            return Behavior::ReadOr(
                params_vec
                    .get(0)
                    .map(|s| s.parse::<u8>().unwrap_or(0))
                    .unwrap_or(0),
            );
        } else if cmd == "read-xor" {
            return Behavior::ReadXor(
                params_vec
                    .get(0)
                    .map(|s| s.parse::<u8>().unwrap_or(0))
                    .unwrap_or(0),
            );
        } else if cmd == "write" {
            return Behavior::Write(
                params_vec
                    .get(0)
                    .map(|s| s.parse::<u8>().unwrap_or(0))
                    .unwrap_or(0),
            );
        } else if cmd == "read-anchor" {
            return Behavior::ReadAnchor(
                params_vec
                    .get(0)
                    .map(|s| s.parse::<u8>().unwrap_or(0))
                    .unwrap_or(0),
            );
        } else if cmd == "write-anchor" {
            return Behavior::WriteAnchor(
                params_vec
                    .get(0)
                    .map(|s| s.parse::<u8>().unwrap_or(0))
                    .unwrap_or(0),
            );
        } else if cmd == "absolute-x" {
            return Behavior::AbsoulteX(
                params_vec
                    .get(0)
                    .map(|s| s.parse::<u8>().unwrap_or(0))
                    .unwrap_or(0),
            );
        } else if cmd == "absolute-y" {
            return Behavior::AbsoulteY(
                params_vec
                    .get(0)
                    .map(|s| s.parse::<u8>().unwrap_or(0))
                    .unwrap_or(0),
            );
        } else if cmd == "jne" {
            return Behavior::Jne(
                params_vec
                    .get(0)
                    .map(|s| s.parse::<u8>().unwrap_or(0))
                    .unwrap_or(0),
            );
        } else if cmd == "repeat" {
            return Behavior::Repeat(
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            );
        } else if cmd == "transition" {
            return Behavior::Transition(params_vec.get(0).unwrap_or(&""));
        } else if cmd == "color" {
            return Behavior::Color(params_vec.get(0).unwrap_or(&""));
        } else if cmd == "piece" {
            return Behavior::Piece(params_vec.get(0).unwrap_or(&""));
        } else if cmd == "set-state" {
            return Behavior::SetState((
                params_vec.get(0).unwrap_or(&""),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<u8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "if-state" {
            return Behavior::IfState((
                params_vec.get(0).unwrap_or(&""),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<u8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        // } else if cmd == "movl" {
        //     return Behavior::Movl((
        //         params_vec.get(0).unwrap_or(&""),
        //         params_vec
        //             .get(1)
        //             .map(|s| s.parse::<u8>().unwrap_or(0))
        //             .unwrap_or(0),
        //     ));
        // } else if cmd == "movr" {
        //     return Behavior::Movr((
        //         params_vec.get(0).unwrap_or(&""),
        //         params_vec
        //             .get(1)
        //             .map(|s| s.parse::<u8>().unwrap_or(0))
        //             .unwrap_or(0),
        //     ));
        } else if cmd == "piece-on" {
            return Behavior::PieceOn((
                params_vec.get(0).unwrap_or(&""),
                (
                    params_vec
                        .get(1)
                        .map(|s| s.parse::<i8>().unwrap_or(0))
                        .unwrap_or(0),
                    params_vec
                        .get(2)
                        .map(|s| s.parse::<i8>().unwrap_or(0))
                        .unwrap_or(0),
                ),
            ));
        } else if cmd == "place-move" {
            return Behavior::PlaceMove((
                params_vec.get(0).unwrap_or(&""),
                (
                    params_vec
                        .get(1)
                        .map(|s| s.parse::<i8>().unwrap_or(0))
                        .unwrap_or(0),
                    params_vec
                        .get(2)
                        .map(|s| s.parse::<i8>().unwrap_or(0))
                        .unwrap_or(0),
                ),
            ));
        } else if cmd == "place-stay" {
            return Behavior::PlaceStay((
                params_vec.get(0).unwrap_or(&""),
                (
                    params_vec
                        .get(1)
                        .map(|s| s.parse::<i8>().unwrap_or(0))
                        .unwrap_or(0),
                    params_vec
                        .get(2)
                        .map(|s| s.parse::<i8>().unwrap_or(0))
                        .unwrap_or(0),
                ),
            ));
        } else if cmd == "color-on" {
            return Behavior::ColorOn((
                params_vec.get(0).unwrap_or(&""),
                (
                    params_vec
                        .get(1)
                        .map(|s| s.parse::<i8>().unwrap_or(0))
                        .unwrap_or(0),
                    params_vec
                        .get(2)
                        .map(|s| s.parse::<i8>().unwrap_or(0))
                        .unwrap_or(0),
                ),
            ));
        } else if cmd == "absolute" {
            return Behavior::Absoulte((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<u8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<u8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "take-move" {
            return Behavior::TakeMove((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "take" {
            return Behavior::Take((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "jump" {
            return Behavior::Jump((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "move" {
            return Behavior::Move((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "catch" {
            return Behavior::Catch((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "shift" {
            return Behavior::Shift((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "danger" {
            return Behavior::Danger((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "enemy" {
            return Behavior::Enemy((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "friendly" {
            return Behavior::Friendly((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "peek" {
            return Behavior::Peek((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "anchor" {
            return Behavior::Anchor((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "observe" {
            return Behavior::Observe((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "bound" {
            return Behavior::Bound((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "edge" {
            return Behavior::Edge((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "corner" {
            return Behavior::Corner((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "edge-left" {
            return Behavior::EdgeLeft((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "edge-right" {
            return Behavior::EdgeRight((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "edge-top" {
            return Behavior::EdgeTop((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "edge-bottom" {
            return Behavior::EdgeBottom((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "corner-top-left" {
            return Behavior::CornerTopLeft((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "corner-top-right" {
            return Behavior::CornerTopRight((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "corner-bottom-left" {
            return Behavior::CornerBottomLeft((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        } else if cmd == "corner-bottom-right" {
            return Behavior::CornerBottomRight((
                params_vec
                    .get(0)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
                params_vec
                    .get(1)
                    .map(|s| s.parse::<i8>().unwrap_or(0))
                    .unwrap_or(0),
            ));
        }

        Behavior::End
    }
}