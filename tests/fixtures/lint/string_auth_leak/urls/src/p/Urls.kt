package p

class Urls {
    val plain = "http://user:pwd@host"
    val path = "some text http://user:pwd@host.com:8080/path?q=1 more"
    val twoMatches = "x http://u:p@h and y://u:p@h"
    val laterScheme = "  :// u:p@h, abc://u:p@h"
    val legal = "svn+ssh://us.er_!~*'():p%2F;&=+$,-@ho_st"
    val accent = "é http://user:pwd@host"
    val raw = """http://user:pwd@host"""
    val noUser = "http://:pwd@host"
    val noPassword = "http://user:@host"
    val noHost = "http://user:pwd@"
    val noScheme = "://user:pwd@host"
    val noAt = "http://user:pwd"
    val slash = "http://user/x:pwd@host"
    val badScheme = "ht*tp://user:pwd@host"
    val schemeAfterStar = "ht*tp://user:pwd@host"
    fun withDefault(x: String = "http://u:p@h") {}
}

class Twice(val q: String = "ftp://u:p@h")

fun local() {
    val s = "rtsp://admin:secret@192.168.1.65:554/stream"
    println("http://a:b@c")
}
