package p

const val A = "/sdcard"
const val B = "/sdcard/x"
val c = "/mnt/sdcard/x"
val d = "/mnt/sdcard"
val e = "/system/media/sdcard"
val g = "file://sdcard/x"
val h = "file:///sdcard/x"
val i = "file://sdcard"
val j = "/data/data/x"
val k = "/data/user/0"
val l = "/data/datax"
val m = "sdcard"
val n = ""
val o = "x/sdcard"
val q = "/SDCARD"
val r = "/sdcardx"
val s = "file:/sdcard/"
val t = "/data/user"
val u = " /sdcard"
val v = "/system/media/sdcar"

fun f(a: String) {
    println("${a}/sdcard/x")
    println("/sdcard/$a")
    println("$a/data/data/x")
    println("\u002Fsdcard")
    println("\u0041/sdcard")
    println("/\u0073dcard")
    println("/sdcard\u0041")
    println("x\u002Fsdcard")
    println("\t\u002Fsdcard")
    println("\u0009/sdcard")
    println("/data/data\u002F")
    println("/sd\ncard")
    println("\t/sdcard")
    println("/sdcard\t")
    println("\$/sdcard")
    println("\\/sdcard")
    println("/sd" + "card")
    println('/')
    println("${"/sdcard/y"}")
    println("""/sdcard/raw""")
    println("""
/sdcard/second line""")
    println("""x
        /data/data/indented""")
    println("""a$a/sdcard/x""")
    println("""a"/sdcard""")
    println("""\/sdcard""")
    println("""/sdcard\""")
    println("$/sdcard")
    println("$1/sdcard")
    println("${a}$/data/user/1")
    when (a) {
        "/data/user/w" -> {}
    }
}
