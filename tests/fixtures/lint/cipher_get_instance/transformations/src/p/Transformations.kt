package p

import java.security.MessageDigest
import javax.crypto.Cipher
import javax.crypto.Cipher as Ci

class Transformations {
    fun algorithmOnly() {
        Cipher.getInstance("AES")
        Cipher.getInstance("DES")
        Cipher.getInstance("DESede")
        Cipher.getInstance("RSA")
        Cipher.getInstance("aes")
        Cipher.getInstance("")
    }

    fun ecb(s: String) {
        Cipher.getInstance("AES/ECB/NoPadding")
        Cipher.getInstance("AES/ECB")
        Cipher.getInstance("/ECB")
        Cipher.getInstance("ECB")
        Cipher.getInstance("AES/ECB2/NoPadding")
        Cipher.getInstance("RSA/ECB/PKCS1Padding")
        Cipher.getInstance("rsa/ECB/PKCS1Padding")
        Cipher.getInstance("AES/CBC/PKCS5Padding")
        Cipher.getInstance("AES/GCM/NoPadding")
        Cipher.getInstance(s)
        Cipher.getInstance("$s/ECB")
    }

    fun forms() {
        Cipher.getInstance("AES/" + "ECB/NoPadding")
        Cipher.getInstance("AES" + "/ECB")
        Cipher.getInstance(("AES"))
        Cipher.getInstance(("AES/ECB/NoPadding"))
        Cipher.getInstance("""AES/ECB/NoPadding""")
        Cipher.getInstance("AES/ECB/NoPadding")
        Cipher.getInstance("DESede")
        Cipher.getInstance("${"AES"}/ECB/NoPadding")
        Cipher.getInstance("A\"ES/ECB")
        javax.crypto.Cipher.getInstance("AES")
        Ci.getInstance("AES/ECB/PKCS5Padding")
        Cipher
            .getInstance("DES")
        Cipher.getInstance("AES", "AndroidOpenSSL")
        Cipher.getInstance("AES/ECB/NoPadding", "AndroidOpenSSL")
    }

    fun notCipher() {
        MessageDigest.getInstance("AES")
        MessageDigest.getInstance("AES/ECB/NoPadding")
    }
}
