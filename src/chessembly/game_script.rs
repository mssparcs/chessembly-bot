pub const GAME_SCRIPT: &'static str = 
"piece(tempest-rook)
    {
        take-move(1, 1)
        { take-move(1, 0) repeat(1) }
        take-move(0, 1) repeat(1)
    } {
        take-move(1, -1)
        { take-move(1, 0) repeat(1) }
        take-move(0, -1) repeat(1)
    } {
        take-move(-1, 1)
        { take-move(-1, 0) repeat(1) }
        take-move(0, 1) repeat(1)
    }
    take-move(-1, -1)
    { take-move(-1, 0) repeat(1) }
    take-move(0, -1) repeat(1);
piece(bouncing-bishop)
    {
        do take-move(1, 1) while
        edge(1, 1)
        { take-move(-1, 1) repeat(1) }
        take-move(1, -1) repeat(1)
    } {
        do take-move(-1, 1) while
        edge(-1, 1)
        { take-move(1, 1) repeat(1) }
        take-move(-1, -1) repeat(1)
    } {
        do take-move(1, -1) while
        edge(1, -1)
        { take-move(1, 1) repeat(1) }
        take-move(-1, -1) repeat(1)
    }
    do take-move(-1, -1) while
    edge(-1, -1)
    { take-move(1, -1) repeat(1) }
    take-move(-1, 1) repeat(1);
piece(dozer)
    { take-move(-2, 1) }
    { take-move(-1, 1) }
    { take-move(0, 1) }
    { take-move(1, 1) }
    take-move(2, 1);
piece(cannon)
    { do take(1, 0) enemy(0, 0) not while jump(1, 0) repeat(1) }
    { do take(-1, 0) enemy(0, 0) not while jump(-1, 0) repeat(1) }
    { do take(0, 1) enemy(0, 0) not while jump(0, 1) repeat(1) }
    { do take(0, -1) enemy(0, 0) not while jump(0, -1) repeat(1) }
    { do peek(1, 0) while anchor(1, 0) friendly(0, 0) move(1, 0) repeat(1) }
    { do peek(-1, 0) while anchor(1, 0) friendly(0, 0) move(-1, 0) repeat(1) }
    { do peek(0, 1) while anchor(1, 0) friendly(0, 0) move(0, 1) repeat(1) }
    do peek(0, -1) while anchor(1, 0) friendly(0, 0) move(0, -1) repeat(1);";
