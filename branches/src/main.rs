fn main() {
    //if_1();
    //loop_1();
    //loop_2();
    //loop_3();
    //while_1();
    for_1();
}

fn if_1() {
    let condition = true;
    let number = if condition { 5 } else { 6 };

    println!("The value of number is: {number}");
}

fn loop_1() {
    loop {
        println!("again!");
    }
}

fn loop_2() {
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("The result is {result}");
}

fn loop_3() {
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        'in_loop: loop {
            println!("remaining = {}",remaining);
            if remaining == 9 {
                break 'in_loop;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }
        count +=1;
    }
    println!("End count = {}",count);
}

fn while_1() {
    let mut number = 3;

    while  number != 0 {
        println!("{number}");

        number -= 1;
    }

    println!("LIFTOFF!!!");
}

fn for_1() {
    for number in (1..4).rev() {
        println!("{number}!");
    }
    println!("LIFTOFF!!!");
}
