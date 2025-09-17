mod core_category;//more as categories of tables, morphism / functors between them and only the generalized categorical fibred product(join) operation
mod core_finSet;
//use core_category::*;
use core_finSet::*;


use dashmap::DashSet;
use rayon::iter::IntoParallelRefIterator;

fn main() {
    println!("Hello, world!");

    //let s: PrimitiveType = "123".to_string().cast(PrimitiveTypeSignature::INT);

   // let a: TypeSignature = TypeSignature::Primitive(PrimitiveTypeSignature::INT);

    //test for finset composition

    let f1 = FinSet_1{ mapping: vec![1,2,0,2] };
    let f2 = FinSet_1{ mapping: vec![2,0,1] };
    let cst = FinSet_1{ mapping: vec![1,1,0] };
    let ftemp = FinSet_1{ mapping: vec![4,2] };
    let f3 = ftemp << cst << f2 << f1.clone();

    println!("{:?}", f3.mapping);
    let section: Vec<String> = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    let pulled = f1.pullback(&section);
    println!("{:?}", pulled);

    

    /*let a: TypeSignature = TypeSignature::Primitive(PrimitiveTypeSignature::INT);
    println("{:?}", a.arity());

    







    let f1 = FILTER{
        name: "f1".to_string(),
        src_sig: TypeSignature{signature: vec![PrimitiveTypeSignature::INT]},
        mapping: |input: &Vec<PrimitiveType>| -> bool {
            match &input[0]{
                PrimitiveType::INT(i) => *i > 10,
                _ => false
            }
        }
    };
    let f2 = FILTER{
        name: "f2".to_string(),
        src_sig: TypeSignature{signature: vec![PrimitiveTypeSignature::INT]},
        mapping: |input: &Vec<PrimitiveType>| -> bool {
            match &input[0]{
                PrimitiveType::INT(i) => *i < 20,
                _ => false
            }
        }
    };

    let f3: FILTER = f1 + f2;
    let f4: FILTER = f1 - f2;
    let f5: FILTER = f1 * f2;
    let f6: FILTER = !&f1;

    let g1 = MORPHISM{
        name: "g1".to_string(),
        mor_sig: MorphismSignature{
            from: TypeSignature{signature: vec![PrimitiveTypeSignature::INT]},
            to: TypeSignature{signature: vec![PrimitiveTypeSignature::INT]}
        },
        mapping: |input: &Vec<PrimitiveType>| -> Vec<PrimitiveType> {
            match &input[0]{
                PrimitiveType::INT(i) => vec![PrimitiveType::INT(i + 1)],
                _ => vec![PrimitiveType::NULL]
            }
        }
    };
    let g2 = MORPHISM{
        name: "g2".to_string(),
        mor_sig: MorphismSignature{
            from: TypeSignature{signature: vec![PrimitiveTypeSignature::INT]},
            to: TypeSignature{signature: vec![PrimitiveTypeSignature::INT]}
        },
        mapping: |input: &Vec<PrimitiveType>| -> Vec<PrimitiveType> {
            match &input[0]{
                PrimitiveType::INT(i) => vec![PrimitiveType::INT(i * 2)],
                _ => vec![PrimitiveType::NULL]
            }
        }
    };

    let g3: MORPHISM = g2 << g1;
    let g4: MORPHISM = g1 << g3;*/
    
}
