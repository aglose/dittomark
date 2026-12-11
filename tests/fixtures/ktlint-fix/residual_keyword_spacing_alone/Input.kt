package p

class K {
    var x: Int = 0
        get () = field
        set  (value) {
            field = value
        }
    val y: Int
        get() = 1
}

fun k(a: Int, f: () -> Unit): Int {
    if(a > 0){
        f()
    }
    else{
        f()
    }
    if  (a > 1) f() else/* c */ f()
    try{
        f()
    }catch(e: IllegalStateException){
        f()
    }
    catch  (e: Exception) {
        f()
    }

    finally{
        f()
    }
    for(i in 0..a) f()
    while(a < 0) f()
    do{ f() }while(a < 0)
    return when(a) {
        1 -> 1
        else-> 2
    }
}
