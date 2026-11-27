#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

#[unsafe(no_mangle)]
fn main() -> i32 {
    let mut f0 = 0;
    let mut f1 = 1;
    print!("{} {}",f0,f1);
    let mut cnt = 2;
    loop{
        cnt += 1;
        let tmp = f1;
        f1 = f0 + f1;
        f0 = tmp;
        print!(" {f1}");
        if cnt == 10{
            break;
        }
    }
    println!("\nmy app ended");
    0
}

