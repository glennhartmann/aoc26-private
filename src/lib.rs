// This is probably more appropriate as a derive macro? But I don't know how to write those.
#[macro_export]
macro_rules! char_enum {
    ( $n:ident, $( ($i:ident, $v:expr) ),+ ) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        enum $n {
            $(
                $i,
            )+
        }

        impl From<char> for $n {
            fn from(c: char) -> Self {
                match c {
                    $(
                        $v => Self::$i,
                    )+
                    _ => panic!("invalid input"),
                }
            }
        }

        impl std::fmt::Display for $n {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    $(
                        Self::$i => write!(f, "{}", $v)?,
                    )+
                }
                Ok(())
            }
        }
    };
}

// The rest of these macros should probably be just regular generic code... I got carried away
// learning how to do macros.
#[macro_export]
macro_rules! grid {
    ( $n:ident, $e:ty ) => {
        #[derive(Clone, Debug, Eq, PartialEq, derive_more::Deref, derive_more::DerefMut)]
        struct $n(Vec<Vec<$e>>);

        #[allow(dead_code)]
        impl $n {
            fn width(&self) -> usize {
                self[0].len()
            }

            fn height(&self) -> usize {
                self.len()
            }

            fn at(&self, x: usize, y: usize) -> &$e {
                &self[y][x]
            }

            fn at_point(&self, p: &Point2d<usize>) -> &$e {
                self.at(p.x(), p.y())
            }

            fn at_usizes(&self, u: (usize, usize)) -> &$e {
                self.at(u.0, u.1)
            }

            fn at_mut(&mut self, x: usize, y: usize) -> &mut $e {
                &mut self[y][x]
            }

            fn at_point_mut(&mut self, p: &Point2d<usize>) -> &mut $e {
                self.at_mut(p.x(), p.y())
            }

            fn at_usizes_mut(&mut self, u: (usize, usize)) -> &mut $e {
                self.at_mut(u.0, u.1)
            }

            fn for_each<F>(self, f: &mut F)
            where
                Self: Sized,
                F: FnMut(usize, usize, &$e),
            {
                self.iter().enumerate().for_each(|(y, row)| {
                    row.iter().enumerate().for_each(|(x, tile)| f(x, y, tile))
                });
            }

            fn map<B, F>(self, f: &mut F) -> Vec<Vec<B>>
            where
                Self: Sized,
                F: FnMut(usize, usize, &$e) -> B,
            {
                self.iter().enumerate().map(|(y, row)| {
                    row.iter().enumerate().map(|(x, tile)| f(x, y, tile)).collect()
                }).collect()
            }
        }
    };
}

#[macro_export]
macro_rules! grid_display {
    ( $n:ident ) => {
        impl std::fmt::Display for $n {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                for (i, row) in self.iter().enumerate() {
                    if i > 0 {
                        writeln!(f)?;
                    }
                    for tile in row {
                        write!(f, "{}", tile)?;
                    }
                }
                Ok(())
            }
        }
    };
}

#[macro_export]
macro_rules! char_enum_grid_extras {
    ( $n:ident, $e:ident ) => {
        impl From<&Vec<&str>> for $n {
            fn from(v: &Vec<&str>) -> Self {
                Self(
                    v.iter()
                        .map(|row| row.chars().map($e::from).collect())
                        .collect(),
                )
            }
        }

        grid_display!($n);
    };
}
