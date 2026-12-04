package p

class Formats {
    val s = "http://user:%s@host"
    val width = "http://user:%10s@host"
    val flags = "http://user:%-5s@host"
    val comma = "http://user:%,s@host"
    val paren = "http://user:%(s@host"
    val zero = "http://user:%05s@host"
    val precision = "http://user:%.2s@host"
    val both = "http://user:%1.5s@host"
    val time = "http://user:%Ts@host"
    val doubleS = "http://user:%ss@host"
    val percent = "http://user:%%s@host"
    val dot = "http://user:%.s@host"
    val letter = "http://user:%as@host"
    val notEnd = "http://user:%sx@host"
    val notStart = "http://user:x%s@host"
    val first = "http://u:%s@h then http://u:p@h"
}
