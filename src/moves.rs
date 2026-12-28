#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Issued,
    Accepted,
    Delivered,
    Waiting,
    Closed,
    Cancelled,
}

impl State {
    pub fn word(self) -> &'static str {
        match self {
            State::Issued => "issued",
            State::Accepted => "accepted",
            State::Delivered => "delivered",
            State::Waiting => "waiting",
            State::Closed => "closed",
            State::Cancelled => "cancelled",
        }
    }

    pub fn turn(self) -> Option<(Who, &'static str)> {
        match self {
            State::Issued => Some((Who::Receiver, "accept")),
            State::Accepted => Some((Who::Receiver, "deliver")),
            State::Waiting => Some((Who::Receiver, "waiting on the owner, then deliver")),
            State::Delivered => Some((Who::Issuer, "check or reject")),
            State::Closed | State::Cancelled => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    Issuer,
    Receiver,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    Accept,
    Deliver,
    Check,
    Reject,
    Wait,
    Cancel,
}

pub struct Rule {
    pub word: &'static str,
    pub done: &'static str,
    pub from: &'static [State],
    pub to: State,
    pub who: Who,
    pub needs_saw: bool,
}

impl Move {
    pub const ALL: [Move; 6] = [
        Move::Accept,
        Move::Deliver,
        Move::Check,
        Move::Reject,
        Move::Wait,
        Move::Cancel,
    ];

    #[rustfmt::skip]
    pub fn rule(self) -> Rule {
        use State::*;
        use Who::*;
        let (word, done, from, to, who, needs_saw): (_, _, &[State], _, _, _) = match self {
            Move::Accept  => ("accept",  "accepted",  &[Issued, Waiting],   Accepted,  Receiver, false),
            Move::Deliver => ("deliver", "delivered", &[Accepted, Waiting], Delivered, Receiver, true),
            Move::Check   => ("check",   "checked",   &[Delivered],         Closed,    Issuer,   true),
            Move::Reject  => ("reject",  "rejected",  &[Delivered],         Accepted,  Issuer,   true),
            Move::Wait    => ("wait",    "waiting",   &[Accepted, Waiting], Waiting,   Receiver, true),
            Move::Cancel  => ("cancel",  "cancelled", &[Issued, Accepted, Delivered, Waiting], Cancelled, Issuer, true),
        };
        Rule { word, done, from, to, who, needs_saw }
    }

    pub fn named(word: &str) -> Option<Move> {
        Move::ALL.into_iter().find(|step| step.rule().word == word)
    }
}
