
const INTEGER_BASE: u64 = 1u64 << 32;

struct Integer {
    chunks: Vec<u32>
}

impl Integer {
    fn parse_long_digit(digit: &str) -> Vec<u32> {
        /* Парсим по 9 елементов, чтобы максимальная часть каждого не превышала 999999999. Так как 999999999 > u32::MAX, то собираем в u64 */
        let mut digit_chunks = digit.as_bytes().rchunks(9).map(|x| std::str::from_utf8(x).unwrap().parse().unwrap()).collect::<Vec<u64>>();
        /* Далее, для получения числа в базе необходимо последовательно разделять число на базу, вытаскивая остаток
            до тех пор, пока от числа не останется 0.
            Последовательно берем первое число. Затем делим "в столбик". Полученный остаток добавляем в конец.
         */
        let mut result: Vec<u32> = vec![];
        let base = INTEGER_BASE;
        while digit_chunks.len() > 0 {
            let mut head = digit_chunks.pop().unwrap();
            for digit in digit_chunks.iter_mut().rev() {
                let b = head * 1_000_000_000 + *digit;
                head = b % base as u64;
                *digit = b / base as u64;
            }
            result.push(head as u32);
        };
        result
    }
    pub fn from_string(s: &str) -> Integer {
        Integer {
            chunks: Integer::parse_long_digit(s)
        }
    }

    fn from_prepared(v: Vec<u32>) -> Integer {
        Integer {
            chunks: v
        }
    }

    fn to_decimal_base(&self) -> Vec<u64> {
        /*
            Делаем то же, что и в переводе из 10 в 32: последовательно делим в столбик и вытаскиваем остатки
        */
        let mut digits: Vec<u64> = self.chunks.iter().map(|x| *x as u64).collect();
        let mut result: Vec<u64> = Vec::with_capacity(self.chunks.len()+1);

        while digits.len() > 0 {
            let mut rest = digits.pop().unwrap() as u128;
            for digit in digits.iter_mut().rev() {
                let tmp = rest * INTEGER_BASE as u128 + *digit as u128;
                rest = tmp % 10_000_000_000;
                *digit = (tmp / 10_000_000_000) as u64;
            }
            result.push(rest as u64);
        }
        result
    }

    pub fn add(&self, other: &Integer) -> Integer {
        let first = &self.chunks;
        let second = &other.chunks;

        let mut rest=0u64;
        let base = 1u64 << 32;
        let length = first.len().max(second.len());
        let mut result: Vec<u32> = Vec::with_capacity(length+1);
        for index in (0..length) {
            let left = *first.get(index).unwrap_or(&0) as u64;
            let right = *second.get(index).unwrap_or(&0) as u64;
            let buf = left + right + rest;
            rest = buf / base;
            let res = buf % base;
            result.push(res as u32);
        }
        if rest != 0 {
            result.push(rest as u32);
        }
        Integer::from_prepared(result)
    }

    pub fn sub(&self, other: &Integer) -> Integer {
        let first = &self.chunks;
        let second = &other.chunks;

        let mut rest=0u64;
        let length = first.len().max(second.len());
        let mut result: Vec<u32> = Vec::with_capacity(length+1);
        for index in (0..length) {
            let left = *first.get(index).unwrap_or(&0) as u64;
            let right = *second.get(index).unwrap_or(&0) as u64;
            let tmp;
            if left < right + rest {
                tmp = left + INTEGER_BASE - right - rest;
                rest = 1;
            }
            else {
                tmp = left - rest -right;
                rest = 0;
            }
            result.push(tmp as u32);
        }
        if rest != 0 {
            result.push(rest as u32);
        }
        Integer::from_prepared(result)
    }

    pub fn to_string(&self) -> String {
        let mut digit = self.to_decimal_base();
        digit.reverse();
        digit
            .iter()
            .map(|x| x.to_string())
            .map(|x| {if x.len() == 10 {x} else {String::from("0").repeat(10-x.len()) + x.as_str()}})
            .reduce(|prev, cur| prev + cur.as_str())
            .unwrap()
            .chars()
            .skip_while(|x| {*x == '0'})
            .collect::<String>()
            .max(0.to_string())
    }

}

#[cfg(test)]
mod integer_tests {
    use crate::ast::number::Integer;

    #[test]
    fn string_mapping() {
        let s1 = "0";
        let s2 = "100";
        let s3 = "1000000";
        let s4 = "99999999";
        let s5 = "123456789123456789";
        let s6 = "929394959129319239192391";
        let s7 = "99299292992929292992929993939934994959697979899292923929313291923";
        let s8 = "10020030040050000000000000000000000000000000000000000000000000000000000000000000000000";

        let i1 = Integer::from_string(s1);
        let i2 = Integer::from_string(s2);
        let i3 = Integer::from_string(s3);
        let i4 = Integer::from_string(s4);
        let i5 = Integer::from_string(s5);
        let i6 = Integer::from_string(s6);
        let i7 = Integer::from_string(s7);
        let i8 = Integer::from_string(s8);

        assert_eq!(i1.to_string(), s1);
        assert_eq!(i2.to_string(), s2);
        assert_eq!(i3.to_string(), s3);
        assert_eq!(i4.to_string(), s4);
        assert_eq!(i5.to_string(), s5);
        assert_eq!(i6.to_string(), s6);
        assert_eq!(i7.to_string(), s7);
        assert_eq!(i8.to_string(), s8);
    }

    #[test]
    fn add_1_to_9999999999999999999999999999999999999999999999() {
        let s1 = "1";
        let s2 = "9999999999999999999999999999999999999999999999";
        let first = Integer::from_string(s1);
        let second = Integer::from_string(s2);

        let sum = first.add(&second);
        assert_eq!(sum.to_string(), "10000000000000000000000000000000000000000000000");
    }

    #[test]
    fn sub_1_from_10000000000000000000000000000000000000000000000() {
        let s1 = "1";
        let s2 = "10000000000000000000000000000000000000000000000";
        let first = Integer::from_string(s1);
        let second = Integer::from_string(s2);

        let sum = second.sub(&first);
        assert_eq!(sum.to_string(), "9999999999999999999999999999999999999999999999");
    }
}