package own.membercall

import own.decl.topFun
import own.decl.topVal

class M {
    fun topFun() = 2

    val topVal = 3

    fun g() = topFun() + topVal
}
