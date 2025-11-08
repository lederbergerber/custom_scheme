use std::str::Chars;

pub struct TextIterator<'a> {
    current_line: usize,
    current_line_position: usize,
    source: Chars<'a>
}

pub struct TextIteratorElement {
    elem: char,
    line_index: usize,
    char_index: usize
}

impl<'a> TextIterator<'a> {
    pub fn new(string: &str) -> TextIterator {
        TextIterator {
            current_line: 0,
            current_line_position: 0,
            source: string.chars()
        }
    }
}

impl<'a> Iterator for TextIterator<'a> {
    type Item = TextIteratorElement;

    fn next(&mut self) -> Option<Self::Item> {
        let opt_result = self.source.next();
        match opt_result {
            Some(elem) => {
                let mut next_line = self.current_line;
                let mut next_position = self.current_line_position;

                if elem == '\n' {
                    next_line = self.current_line + 1;
                    next_position = 0;
                } else {
                    next_line = self.current_line;
                    next_position = self.current_line_position + 1;
                }

                let result = Some(TextIteratorElement {
                    elem: elem,
                    line_index: self.current_line,
                    char_index: self.current_line_position,
                });

                self.current_line = next_line;
                self.current_line_position = next_position;

                result
            },
            None => None
        }
    }
}

pub struct Text {
    string: String
}

impl Text {
    pub fn new(string: String) -> Text {
        Text {
            string: string
        }
    }

    pub fn iter(&self) -> TextIterator {
        TextIterator::new(self.string.as_str())
    }

    fn get_filler_string(&self, start_underline_position: usize, finish_underline_position: usize) -> String {

        let mut pointer_string = String::new();
        for _ in 0..start_underline_position {
            pointer_string.push(' ');
        }
        for _ in start_underline_position..=finish_underline_position {
            pointer_string.push('^');
        }
        pointer_string
    }

    pub fn get_underlined_text(&self,
                               start_line: usize,
                               start_line_position: usize,
                               end_line: usize,
                               end_line_position: usize
    ) -> String {
        assert!(start_line <= end_line);
        let mut result = String::new();
        let lines = self.string.lines().collect::<Vec<&str>>();
        let slices = &lines[start_line..=end_line];

        if start_line == end_line {
            result.push_str(slices[0]);
            result.push('\n');
            result.push_str(self.get_filler_string(start_line_position, end_line_position).as_str());
            result.push('\n');
        }
        else {
            result.push_str(slices[0]);
            result.push('\n');
            result.push_str(self.get_filler_string(start_line_position, slices[0].len()-1).as_str());
            result.push('\n');

            for string in &slices[1..(slices.len()-1)] {
                result.push_str(string);
                result.push('\n');
                result.push_str(self.get_filler_string(0, string.len()-1).as_str());
                result.push('\n');
            }

            result.push_str(slices[slices.len()-1]);
            result.push('\n');
            result.push_str(self.get_filler_string(0, end_line_position).as_str());
            result.push('\n');
        }
        result
    }
}