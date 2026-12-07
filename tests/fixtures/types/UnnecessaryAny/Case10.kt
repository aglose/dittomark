package c10
fun f(list: List<Int>) = list.any(fun(x) = x > 0) || list.any(fun(x) = true)
