
use std::fmt;
#[derive(Debug)]
struct Matrix(f32,f32,f32,f32);

impl fmt::Display for Matrix{
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {

      //      write!(f, "( {}  {} )", self.0, self.1);
      //      write!(f, "\n( {}  {} )", self.2, self.3);
            write!(f,"( {} {} \n {} {}  )", self.0,self.1, self.2, self.3)?;
            //write!(f,"\n( {} {} )",self.1,self.3);
            Ok(())

        }
    }
  

fn transpose(matrix: Matrix) -> Matrix { 
        let Matrix(a,b,c,d) = matrix;
        return Matrix(a,c,b,d);
    }

fn main() {
    println!("1 + 2 = {}", 1 + 2);

    //too long tuple
    //let too_long_tuple = (1,2,3,4,5,6,7,8,9,10,11,12,13);

    /*println!("Too long tuple cannot print {:?}", too_long_tuple);*/
    // Tuples can be destructured to create bindings.
    let tuple = (1, "hello", 4.5, true);
    let (a,b,c,d) = tuple;
    println!("{} {} {} {}", a, b ,c, d);

    let matrix = Matrix(1.1, 1.2, 2.1, 2.2);
     println!("Matrix:\n{}", matrix);
    
    println!("Transpose:\n{}",transpose(matrix));

    
}
