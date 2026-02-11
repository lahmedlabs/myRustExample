use std::io;

fn print_dan(dan: i32){
    println!("------{}단--------",dan);
    for i in 1..=9{
        println!("{} x {} = {}",dan, i, dan * i);
    }
    println!();
}

fn print_gugudan() {
    for i in 2..=9{
        print_dan(i);
    }
}

fn read_dan() -> i32 {
    let mut input = String::new();
    println!("출력할 단을 입력하세요(전체출력은 0): ");
    io::stdin().read_line(&mut input).expect("입력 실패");
    input.trim().parse().expect("숫자가 아닙니다.")
}


fn main(){
    //    print_dan(3);
    //    print_gugudan();

    // let mut input = String::new();
    // println!("출력할 단을 입력하세요(전체출력은 0): ");
    // io::stdin().read_line(&mut input).expect("입력 실패");
    // let dan: i32 = input.trim().parse().expect("숫자가 아닙니다.");

    let dan = read_dan();

    if dan == 0 {
        print_gugudan();
    } else {
        print_dan(dan);
    }
}
