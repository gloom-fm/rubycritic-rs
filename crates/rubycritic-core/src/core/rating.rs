/// `Rating`: a letter from A (cheapest) to F.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rating {
    A,
    B,
    C,
    D,
    F,
}

impl Rating {
    /// Every rating, from best to worst.
    pub const ALL: [Rating; 5] = [Rating::A, Rating::B, Rating::C, Rating::D, Rating::F];

    /// `Rating.from_cost(cost)`.
    pub fn from_cost(cost: f64) -> Self {
        if cost <= 2.0 {
            Rating::A
        } else if cost <= 4.0 {
            Rating::B
        } else if cost <= 8.0 {
            Rating::C
        } else if cost <= 16.0 {
            Rating::D
        } else {
            Rating::F
        }
    }

    /// `to_s`.
    pub fn letter(self) -> &'static str {
        match self {
            Rating::A => "A",
            Rating::B => "B",
            Rating::C => "C",
            Rating::D => "D",
            Rating::F => "F",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Rating;

    #[test]
    fn boundaries_belong_to_the_better_rating() {
        assert_eq!(Rating::from_cost(2.0), Rating::A);
        assert_eq!(Rating::from_cost(2.1), Rating::B);
        assert_eq!(Rating::from_cost(16.0), Rating::D);
        assert_eq!(Rating::from_cost(f64::INFINITY), Rating::F);
        // NaN fails every comparison, as in Ruby.
        assert_eq!(Rating::from_cost(f64::NAN), Rating::F);
    }
}
