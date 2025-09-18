/// Describes how a lazer can move FROM a certain position from 0 - 50.
/// Doing operations on this enum will yield positions outside of this range, however. Functions may clamp these positions into that range, so be careful.
pub enum LazerMovement {
    Slam(i8, i8),
    SlamEnd(i8, i8),
    Move(i8),
    MoveEnd(i8),
    Continue,
}

impl LazerMovement {
    pub fn offset(&mut self, amount: i8) {
        match self {
            LazerMovement::Move(x) | LazerMovement::MoveEnd(x) => {
                *x += amount;
            }
            LazerMovement::Slam(a, b) | LazerMovement::SlamEnd(a, b) => {
                *a += amount;
                *b += amount;
            }
            LazerMovement::Continue => {}
        }
    }

    pub fn scale(&mut self, multipler: f32) {
        match self {
            LazerMovement::Move(x) | LazerMovement::MoveEnd(x) => {
                *x = (*x as f32 * multipler).round() as i8;
            }
            LazerMovement::Slam(a, b) | LazerMovement::SlamEnd(a, b) => {
                *a = (*a as f32 * multipler).round() as i8;
                *b = (*b as f32 * multipler).round() as i8;
            }
            LazerMovement::Continue => {}
        }
    }

    pub fn mirror(&mut self) {
        match self {
            LazerMovement::Move(x) | LazerMovement::MoveEnd(x) => {
                *x = 50 - *x;
            }
            LazerMovement::Slam(a, b) | LazerMovement::SlamEnd(a, b) => {
                *a = 50 - *a;
                *b = 50 - *b;
            }
            LazerMovement::Continue => {}
        }
    }
}

/// Lazer patterns describe a shape of a lazer over an arbitrary amount of time.
///
/// Each element defines the boundries of each section of lazer. Therefore there must be more than one movement in a pattern.
/// Doing operations on a LazerMovement will yield positions outside the range 0..=50, but generating a string will clamp the positions into the range 0..=50
pub struct LazerPattern {
    movements: Vec<LazerMovement>,
}

impl LazerPattern {
    /// Will tilt the whole pattern such that the end of the measure will be displaced by amount.
    /// Rounds to the nearest whole number
    pub fn tilt(&mut self, amount: i8) {
        let total_segments = self.movements.len() as f32;

        for (segment, m) in &mut self.movements.iter_mut().enumerate() {
            let segment = segment as f32;
            let displacement = ((segment / total_segments) * amount as f32)
                .round() as i8;
            
            m.offset(displacement);
        }
    }

    /// Will offset the pattern by amount
    pub fn offset(&mut self, amount: i8) {
        for m in &mut self.movements {
            m.offset(amount);
        }
    }

    /// Will mirror the pattern to the other side
    pub fn mirror(&mut self) {
        for m in &mut self.movements {
            m.mirror();
        }
    }

    /// Scale the lazer pattern by multiplier, will round to the nearest whole number
    pub fn scale(&mut self, multipler: f32) {
        for m in &mut self.movements {
            m.scale(multipler);
        }
    }

    /// Will generate a string associated with a lazer pattern.
    /// This function ignores ending slams, it will only treat it as a Move to the first input.
    /// Automatically determines the slam gap assumning the generation is one measure.
    pub fn generate(&self, lines: usize) -> Vec<char> {
        let slam_gap = if lines < 32 { 
            0 
        } else { 
            (lines / 32) - 1 
        };

        self.generate_with_slam_gap(lines, slam_gap)
    }

    /// Will generate a string associated with a lazer pattern.
    /// This function ignores ending slams, it will only treat it as a Move to the first input.
    pub fn generate_with_slam_gap(&self, lines: usize, slam_gap: usize) -> Vec<char> {
        if !self.verify() {
            panic!("bad pattern")
        };

        let mut result = Vec::with_capacity(lines);

        let total_segments = self.movements.len() - 1;

        let mut trailing_char = '-';

        for s in 0..total_segments {
            let movement = self.movements.get(s).expect("error getting lazer movement");

            // Update the trailing char
            trailing_char = match movement {
                LazerMovement::Move(_) | LazerMovement::Slam(_, _) => ':',
                LazerMovement::MoveEnd(_) | LazerMovement::SlamEnd(_, _) => '-',
                LazerMovement::Continue => trailing_char,
            };

            // It should allow for wierd line amounts
            let mut start = s * lines / total_segments;
            let mut end = (s + 1) * lines / total_segments;

            match movement {
                LazerMovement::Move(x) | LazerMovement::MoveEnd(x) => {
                    result.push(position_to_character(*x));
                    start = start + 1;
                }
                LazerMovement::Slam(a, b) | LazerMovement::SlamEnd(a, b) => {
                    result.push(position_to_character(*a));

                    for _ in 0..slam_gap {
                        result.push(':');
                    }

                    result.push(position_to_character(*b));
                    start = start + slam_gap + 2;
                }
                LazerMovement::Continue => {
                    result.push(trailing_char);
                }
            }

            // If the last line is in this segment, cut it out, it needs special attention
            if s + 1 == total_segments {
                end = end - 1;
            }

            // The rest of the lines are the same
            for _ in start..end {
                result.push(trailing_char);
            }
        }

        // Add the last line
        match self.movements.last().expect("couldn't get last movement") {
            LazerMovement::Move(x) | LazerMovement::MoveEnd(x) => {
                result.push(position_to_character(*x));
            }
            LazerMovement::Slam(a, _) | LazerMovement::SlamEnd(a, _) => {
                result.push(position_to_character(*a));
            }
            LazerMovement::Continue => {
                result.push(trailing_char);
            }
        }

        result
    }

    /// Verify if the pattern is valid or not. Invalid if ends with a slam or has less than 2 movements.
    pub fn verify(&self) -> bool {
        if self.movements.len() < 2 {
            false
        } else {
            match self.movements.last().expect("could retrieve movements not") {
                LazerMovement::Slam(_, _) | LazerMovement::SlamEnd(_, _) => false,
                _ => true,
            }
        }
    }
}

/// Predefine common lazer shapes into LazerPatterns
pub enum LazerShape {
    Triganle,
    Spike,
    End,
    SlamEnd,
}

impl LazerShape {
    /// Get the predefinied LazerPattern of a LazerShape
    // Note how they all end with continue: the end of the lazer depends on the next lazer
    pub fn get_pattern(&self) -> LazerPattern {
        match self {
            LazerShape::Triganle => LazerPattern {
                movements: vec![LazerMovement::Slam(0, 50), LazerMovement::Continue],
            },
            LazerShape::Spike => LazerPattern {
                movements: vec![
                    LazerMovement::Move(0),
                    LazerMovement::Move(50),
                    LazerMovement::Continue,
                ],
            },
            LazerShape::End => LazerPattern {
                movements: vec![LazerMovement::MoveEnd(0), LazerMovement::Continue],
            },
            LazerShape::SlamEnd => LazerPattern {
                movements: vec![LazerMovement::SlamEnd(0, 50), LazerMovement::Continue],
            },
        }
    }
}

fn position_to_character(pos: i8) -> char {
    match pos {
        ..0 => '0',
        0..10 => (b'0' + pos as u8) as char,
        10..36 => (b'A' + pos as u8 - 10) as char,
        _ => (b'a' + pos as u8 - 36) as char,
    }
}
