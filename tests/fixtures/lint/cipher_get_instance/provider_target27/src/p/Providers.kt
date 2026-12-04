package p

import android.os.Build
import java.security.Provider
import java.security.Security
import javax.crypto.Cipher

class Providers {
    fun providers(prov: Provider, name: String) {
        Cipher.getInstance("AES/CBC/PKCS5Padding", "BC")
        Cipher.getInstance("AES", "BC")
        Cipher.getInstance("AES/CBC/PKCS5Padding", "B" + "C")
        Cipher.getInstance("AES/CBC/PKCS5Padding", Security.getProvider("BC"))
        Cipher.getInstance("AES/CBC/PKCS5Padding", java.security.Security.getProvider("BC"))
        Cipher.getInstance("AES/CBC/PKCS5Padding", Security.getProvider("AndroidOpenSSL"))
        Cipher.getInstance("AES/CBC/PKCS5Padding", (Security.getProvider("BC")))
        Cipher.getInstance("AES/CBC/PKCS5Padding", prov)
        Cipher.getInstance("AES/CBC/PKCS5Padding", name)
        Cipher.getInstance("AES/CBC/PKCS5Padding", "bc")
        Cipher.getInstance("AES/CBC/PKCS5Padding", "AndroidOpenSSL")
    }

    fun belowP() {
        if (Build.VERSION.SDK_INT < 28) {
            Cipher.getInstance("AES/CBC/PKCS5Padding", "BC")
        }
        if (Build.VERSION.SDK_INT >= 28) {
            return
        } else {
            Cipher.getInstance("AES/CBC/PKCS5Padding", "BC")
        }
    }

    val field = Cipher.getInstance("AES/CBC/PKCS5Padding", "BC")

    val lambda = { Cipher.getInstance("AES/CBC/PKCS5Padding", "BC") }

    init {
        Cipher.getInstance("AES/CBC/PKCS5Padding", "BC")
    }

    val anonymous = object : Runnable {
        override fun run() {
            Cipher.getInstance("AES/CBC/PKCS5Padding", "BC")
        }
    }
}

fun topLevel() {
    fun local() {
        val c = Cipher.getInstance("AES/CBC/PKCS5Padding", "BC")
    }
    if (Build.VERSION.SDK_INT < 28) {
        class Local {
            fun f() = Cipher.getInstance("AES/CBC/PKCS5Padding", "BC")
        }
    }
}
