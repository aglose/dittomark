package p

import org.apache.http.conn.ssl.AllowAllHostnameVerifier
import org.apache.http.conn.ssl.AllowAllHostnameVerifier as AllowAll
import org.apache.http.conn.ssl.StrictHostnameVerifier

class Verifiers {
    fun a() {
        val v = AllowAllHostnameVerifier()
        val w = org.apache.http.conn.ssl.AllowAllHostnameVerifier()
        val x = AllowAll()
        val o = object : AllowAllHostnameVerifier() {}
        val s = StrictHostnameVerifier()
        val r = ::AllowAllHostnameVerifier
        val t: AllowAllHostnameVerifier? = null
    }
}

class Sub : AllowAllHostnameVerifier()

class SubWithDefaults(val x: Int = 1) : AllowAllHostnameVerifier()

open class Base
class NotIt : Base()
