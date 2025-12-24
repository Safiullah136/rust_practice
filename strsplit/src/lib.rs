// VERSION 2

#[derive(Debug)]
pub struct StrSplit<'haystack, D> {
    remainder: Option<&'haystack str>,
    delimiter: D
}


impl<'haystack, D> StrSplit<'haystack, D> {
    pub fn new(haystack: &'haystack str, delimiter: D) -> Self {
        Self {
            remainder: Some(haystack),
            delimiter,
        }
    }
}

pub trait Delimiter {
    fn find_next(&self, s: &str) -> Option<(usize, usize)>;
}

impl Delimiter for &str {
    fn find_next(&self, s: &str) -> Option<(usize, usize)> {
        s.find(self).map(|start| (start, start + self.len()))
    }
}

impl Delimiter for char {
    fn find_next(&self, s: &str) -> Option<(usize, usize)> {
        s.char_indices().find(|(_, c)| c == self).map(|(start, _)| (start, start + self.len_utf8()))
    }
}

// where 'delimiter: 'haystack  delimiter implements haystack or delimiter contains haystack or it lives at least as long as haystack

impl<'haystack, D> Iterator for StrSplit<'haystack, D> where D: Delimiter {
    type Item = &'haystack str;
    fn next(&mut self) -> Option<Self::Item> {
        if let Some(ref mut remainder) = self.remainder {
            if let Some((delim_start, delim_end)) = self.delimiter.find_next(remainder) {
                let until_delim = &remainder[..delim_start];
                *remainder = &remainder[delim_end..];
                Some(until_delim)
            } else {
                self.remainder.take()
            }
        } else {
            None
        }
    }
} 

// next returns a reference with lifetime that is same as the lifetimes of the two references in struct since both references in struct have same lifetime but here both references don't have same lifetime so lifetime of s is shrinked to shorter lifetime which format string has and that lifetime is the scope of this function. So lifetime of returned reference is scope of this function ???? 

// Above explanation is when StrSplit was:
/*
pub struct StrSplit<'a> {
    remainder: Option<&'a str>,
    delimiter: &'a str
}
*/
// fn until_char<'s>(s: &'s str, c: char) -> &'s str {
//     StrSplit::new(s, &format!("{}", c)).next().unwrap()
// }

fn until_char<'s>(s: &'s str, c: char) -> &'s str {
    StrSplit::new(s, c).next().unwrap()
}

#[test]
fn until_char_test() {
    assert_eq!(until_char("hello world", 'o'), "hell");
}

#[test]
fn it_works() {
    let haystack = "a b c d e";
    let letters = StrSplit::new(haystack, " ");
    assert!(letters.eq(vec!["a", "b", "c", "d", "e"].into_iter()));
}

#[test]
fn tail() {
    let haystack = "a b c d ";
    let letters = StrSplit::new(haystack, " ");
    assert!(letters.eq(vec!["a", "b", "c", "d", ""].into_iter()));
}







// VERSION 1
// #[derive(Debug)]
// pub struct StrSplit<'haystack, 'delimiter> {
//     remainder: Option<&'haystack str>,
//     delimiter: &'delimiter str
// }


// impl<'haystack, 'delimiter> StrSplit<'haystack, 'delimiter> {
//     pub fn new(haystack: &'haystack str, delimiter: &'delimiter str) -> Self {
//         Self {
//             remainder: Some(haystack),
//             delimiter,
//         }
//     }
// }

// // where 'delimiter: 'haystack  delimiter implements haystack or delimiter contains haystack or it lives at least as long as haystack

// impl<'haystack, 'delimiter> Iterator for StrSplit<'haystack, 'delimiter> {
//     type Item = &'haystack str;
//     fn next(&mut self) -> Option<Self::Item> {
//         if let Some(ref mut remainder) = self.remainder {
//             if let Some(next_delim) = remainder.find(self.delimiter) {
//                 let until_delim = &remainder[..next_delim];
//                 *remainder = &remainder[(next_delim + self.delimiter.len())..];
//                 Some(until_delim)
//                 // Some(self.delimiter)
//             } else {
//                 self.remainder.take()
//             }
//         } else {
//             None
//         }
//     }
// } 

// // next returns a reference with lifetime that is same as the lifetimes of the two references in struct since both references in struct have same lifetime but here both references don't have same lifetime so lifetime of s is shrinked to shorter lifetime which format string has and that lifetime is the scope of this function. So lifetime of returned reference is scope of this function ???? 

// // Above explanation is when StrSplit was:
// /*
// pub struct StrSplit<'a> {
//     remainder: Option<&'a str>,
//     delimiter: &'a str
// }
// */
// // fn until_char<'s>(s: &'s str, c: char) -> &'s str {
// //     StrSplit::new(s, &format!("{}", c)).next().unwrap()
// // }

// fn until_char<'s>(s: &'s str, c: char) -> &'s str {
//     StrSplit::new(s, &format!("{}", c)).next().unwrap()
// }

// #[test]
// fn until_char_test() {
//     assert_eq!(until_char("hello world", 'o'), "hell");
// }

// #[test]
// fn it_works() {
//     let haystack = "a b c d e";
//     let letters = StrSplit::new(haystack, " ");
//     assert!(letters.eq(vec!["a", "b", "c", "d", "e"].into_iter()));
// }

// #[test]
// fn tail() {
//     let haystack = "a b c d ";
//     let letters = StrSplit::new(haystack, " ");
//     assert!(letters.eq(vec!["a", "b", "c", "d", ""].into_iter()));
// }



// /*
// str -> [char] = collection of chars
// &str -> &[char]. has starting point of string and length of string info. points to anywhere
// String -> Vec<char> heap allocated

// String -> &str (trivial) asref() becuase &str gets pointer to heap
// &str -> String. &str can be pointer to static memory. String needs to be in heap
// */


