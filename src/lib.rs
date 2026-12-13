use std::fmt;

use aoclib_rs::point::Point2d;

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

#[derive(Clone, Debug, Eq, PartialEq, derive_more::Deref, derive_more::DerefMut)]
pub struct Grid<T>(pub Vec<Vec<T>>);

#[allow(dead_code)]
impl<T> Grid<T> {
    pub fn width(&self) -> usize {
        if self.is_empty() {
            0
        } else {
            self[0].len()
        }
    }

    pub fn height(&self) -> usize {
        self.len()
    }

    pub fn at(&self, x: usize, y: usize) -> &T {
        &self[y][x]
    }

    pub fn at_point(&self, p: &Point2d<usize>) -> &T {
        self.at(p.x(), p.y())
    }

    pub fn at_usizes(&self, u: (usize, usize)) -> &T {
        self.at(u.0, u.1)
    }

    pub fn at_mut(&mut self, x: usize, y: usize) -> &mut T {
        &mut self[y][x]
    }

    pub fn at_point_mut(&mut self, p: &Point2d<usize>) -> &mut T {
        self.at_mut(p.x(), p.y())
    }

    pub fn at_usizes_mut(&mut self, u: (usize, usize)) -> &mut T {
        self.at_mut(u.0, u.1)
    }

    pub fn for_each<F>(self, f: &mut F)
    where
        Self: Sized,
        F: FnMut(usize, usize, &T),
    {
        self.iter()
            .enumerate()
            .for_each(|(y, row)| row.iter().enumerate().for_each(|(x, tile)| f(x, y, tile)));
    }

    pub fn map<B, F>(self, f: &mut F) -> Vec<Vec<B>>
    where
        Self: Sized,
        F: FnMut(usize, usize, &T) -> B,
    {
        self.iter()
            .enumerate()
            .map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .map(|(x, tile)| f(x, y, tile))
                    .collect()
            })
            .collect()
    }
}

impl<T> fmt::Display for Grid<T>
where
    T: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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

impl<T> From<&Vec<&str>> for Grid<T>
where
    T: From<char>,
{
    fn from(v: &Vec<&str>) -> Self {
        Self(
            v.iter()
                .map(|row| row.chars().map(T::from).collect())
                .collect(),
        )
    }
}
