//! The charstrings the interpreter this crate draws with (`read_fonts::ps::cs`) evaluates against
//! the Adobe Type 1 Font Format or Adobe Technical Note #5177, found before it is asked to.
//!
//! Review 2345 found four such defects (2345-T01, T02, T04 and T08), and the owner's A1264 settles
//! what the tree does about them: each is drafted for upstream under `doc/upstream/`, and until a
//! release of the dependency carries the fix, a glyph whose charstring reaches one is refused by
//! name and drawn as `.notdef` — said, rather than drawn wrong (ADR 4027). None of the four can be
//! seen from what the interpreter hands its sink, so each is found by a walk of the tree's own
//! over the charstring's bytes before the interpreter runs: the subsetter's Type 2 walk
//! (`embed::reach`) for a CFF program, and [`type1`]'s walk for a Type 1 one.
//!
//! Each detector names exactly the construction its draft reproduces, and where the interpreter
//! happens to reach the right outline through the defect — the hint replacement of `OtherSubrs`
//! 3 on an otherwise empty stack is every hinted Type 1 font's — the glyph is drawn as before.

pub(crate) mod type1;

#[cfg(test)]
mod tests;

use std::fmt;

/// One of the four constructions, as found in a glyph's charstring.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Defect {
    /// 2345-T01: a `setcurrentpoint` inside a `seac` accent placed away from the base's origin,
    /// followed by a segment drawn from the point it set. The Type 1 Font Format makes the point
    /// absolute in the accent's own character space, and the interpreter assigns it without the
    /// accent's offset, so every later segment of the accent is displaced by that offset.
    AccentPointWithoutOffset,
    /// 2345-T02: one of Technical Note #5177 sections 4.4 to 4.6's arithmetic, storage or
    /// conditional operators, which the interpreter does not implement and answers by clearing
    /// the operand stack. The operator's name, as the note spells it.
    Type2Operator(&'static str),
    /// 2345-T04: an `endchar` inside a subroutine whose caller has bytes after the call. The note's
    /// section 4.7 lets a subroutine end with `endchar`, which ends the glyph; the interpreter
    /// returns to the caller and runs those bytes.
    EndcharInsideCall,
    /// 2345-T08: a `callothersubr` whose results the following `pop`s take, where the interpreter
    /// does not hand them back. It drops the arguments and treats `pop` as doing nothing, so the
    /// next operator reads whatever the stack held below them.
    OtherSubrResults,
}

impl Defect {
    /// The draft of the upstream issue that reproduces the defect, from the repository's root.
    pub(crate) const fn draft(self) -> &'static str {
        match self {
            Self::AccentPointWithoutOffset => {
                "doc/upstream/read-fonts-seac-accent-setcurrentpoint.md"
            }
            Self::Type2Operator(_) => "doc/upstream/read-fonts-type2-arithmetic-operators.md",
            Self::EndcharInsideCall => "doc/upstream/read-fonts-endchar-in-subroutine.md",
            Self::OtherSubrResults => "doc/upstream/read-fonts-othersubrs-pop.md",
        }
    }
}

impl fmt::Display for Defect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = match self {
            Self::AccentPointWithoutOffset => {
                "the charstring interpreter would draw this seac accent displaced: it sets the \
                 current point after a flex without the accent's offset"
                    .to_owned()
            }
            Self::Type2Operator(name) => format!(
                "the charstring interpreter does not implement the Type 2 operator {name}, and \
                 would draw this glyph from a cleared stack"
            ),
            Self::EndcharInsideCall => "the charstring interpreter would go on drawing after an \
                                        endchar inside a subroutine"
                .to_owned(),
            Self::OtherSubrResults => {
                "the charstring interpreter does not return an OtherSubrs call's results to pop, \
                 and would draw this glyph from the wrong operands"
                    .to_owned()
            }
        };
        write!(f, "{what} ({})", self.draft())
    }
}

/// The Type 2 operator 12 `second` of Technical Note #5177 sections 4.4 to 4.6, by the name the
/// note gives it, where the interpreter does not implement it; `div` (12 12) it does.
pub(crate) const fn unimplemented_type2(second: u8) -> Option<&'static str> {
    Some(match second {
        3 => "and",
        4 => "or",
        5 => "not",
        9 => "abs",
        10 => "add",
        11 => "sub",
        14 => "neg",
        15 => "eq",
        18 => "drop",
        20 => "put",
        21 => "get",
        22 => "ifelse",
        23 => "random",
        24 => "mul",
        26 => "sqrt",
        27 => "dup",
        28 => "exch",
        29 => "index",
        30 => "roll",
        _ => return None,
    })
}
