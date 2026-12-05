package c11

class Holder(val ca: CharArray, var cn: CharArray?) {
    fun f(): String {
        println(ca.toString())
        println("$ca $cn")
        println(this.ca.toString())
        println(cn.toString())
        println(cn!!.toString())
        return "" + ca
    }
}
