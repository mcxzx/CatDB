/*
    This module implements the combinatorial category FinSet with its morphisms, in order to provide a concrete realization of category.rs-Morphism related traits for TABLE computations

    Copyright (c) 2025 Zhihao Xu (mcxzx) under GNU GPLv3
*/

use std::ops;
use crate::core_category::*;

//Ob  FinSet_0: all usize values
//Mor FinSet_1: all Vec<usize>, which usize k is mapped to Vec<usize>[k]
pub struct FinSet_1{
    pub mapping: Vec<usize>
}

impl FinSet_1{
    pub fn new(mapping: Vec<usize>) -> Self{
        FinSet_1{ mapping }
    }

    pub fn identity(size: usize) -> Self {
        let mut mapping: Vec<usize> = vec![0; size];
        for i in 0..size {
            mapping[i] = i;
        }
        FinSet_1{ mapping }
    }

    //action on sections of a <T>-valued Bundle with a FinSet-base
    //T will be PrimitiveType for usual TABLE morphisms
    pub fn pullback<T>(&self, section: &Vec<T>) -> Vec<T> where T: Clone {
        let mut result: Vec<T> = vec![];
        for i in 0..self.mapping.len() {
            if self.mapping[i] >= section.len() {
                dbg!(self.mapping[i], section.len());
                panic!("Index out of bounds in pullbacking sections of a FinSet-based {}-Bundle , accessing index {}, but section base length is only {}", std::any::type_name::<T>(), self.mapping[i], section.len());
            }
            result.push(section[self.mapping[i]].clone());
        }
        result
    }
}

impl morphism<Vec<PrimitiveType>> for FinSet_1{
    fn evaluate(&self, input: &Vec<PrimitiveType>) -> Vec<PrimitiveType> {
        self.pullback(input)
    }
}





//composition of FinSet morphisms
impl ops::Shl for FinSet_1{
    type Output = FinSet_1;
    fn shl(self, rhs: Self) -> Self::Output {
        let src_len = rhs.mapping.len();
        let tgt_len = self.mapping.len();
        let mut result: Vec<usize> = vec![0; src_len];
        for i in 0..src_len {
            if rhs.mapping[i] >= tgt_len {
                dbg!(rhs.mapping[i], tgt_len);
                panic!("Index out of bounds in FinSet composition, accessing index {}, but target length is only {}", rhs.mapping[i], tgt_len);
            }
            result[i] = self.mapping[rhs.mapping[i]];
        }
        FinSet_1{ mapping: result }
    }
}

impl Clone for FinSet_1{
    fn clone(&self) -> Self {
        FinSet_1{ mapping: self.mapping.clone() }
    }
}

impl ToString for FinSet_1{
    fn to_string(&self) -> String {
        format!("Perm_{:?}", self.mapping)
    }
}
