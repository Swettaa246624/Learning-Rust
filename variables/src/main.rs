fn main(){

    let sum=my_function(11 ,22);
    println!("The sum is:{}",sum);
    function_6();
    function_5();
    function_4();
    function_3();
    if_else();
   let tup =("Let's GEt Rusty",100_000);
   let (channel,sub_count)=tup;
   let sub_count =tup.1;

   let error_codes=[200,404,500];
   let not_found=error_codes[1];
   let x=error_codes[2];

   let byte=[0; 8];

    

fn my_function(x:i32 ,y:i32)->i32{
    println!("the value of x is:{}",x);
    println!("The value of y is:{}",y);
    x+y
}

fn if_else(){
    let number =5;
        if number <10{

        println!("first condition was true");

    }
    else if number < 22{
        println!("Second condition was true");

    }
    else{
        println!("Condition was false");

    }
}
fn function_3(){
    //control flow
    let condition =true;
    let number=if condition{5} else{6};

}
fn function_4(){
    let mut counter=0;
    let result=loop{
   
        counter+=1;
        if counter==11{
            break counter;
    
    }
    };
    println!("The result is {}",result);
}
fn function_5(){
    // COntrol flow
    let mut number=3;
    while number!=0{
        println!("{}!",number);
        number -=1;
    }
    println!("LIFTOFF!!!");

}

fn function_6(){
    //Control flow
    let a=[10,20,30,40,50];
    for element in a.iter(){
      println!("the value is:{}",element);

    }
    for number in 1..4{
        println!("{}!",number);

    }
}
}