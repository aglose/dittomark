package test.pkg

fun spacing(a :Int,b:Int,c: List<Int>):Int{
    val list = listOf( 1 , 2 , 3 )
    val item = list[ 0 ]
    val range = 1 .. 10
    val sum = a+b*2
    val neg = ! true
    val ref = String :: length
    val len = "abc" . length
    if(a==b){
        return sum
    }
    return item + range.first + len + if (neg) 0 else ref.name.length
}
