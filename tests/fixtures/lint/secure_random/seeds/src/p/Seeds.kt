package p

import java.security.SecureRandom

class Seeds {
    fun fixed(r: SecureRandom) {
        r.setSeed(42)
        r.setSeed(42L)
        r.setSeed(-1L)
        r.setSeed(+1)
        r.setSeed((7))
        r.setSeed(0x10)
        r.setSeed(0b1010)
        r.setSeed(1_000_000L)
        r.setSeed(1 + 2)
        r.setSeed(3 * 4 - 5)
        r.setSeed(byteArrayOf(1, 2, 3))
        r.setSeed(byteArrayOf())
        r.setSeed(byteArrayOf(-1, (2)))
    }

    fun time(r: SecureRandom) {
        r.setSeed(System.currentTimeMillis())
        r.setSeed(System.nanoTime())
        r.setSeed(java.lang.System.nanoTime())
        r.setSeed((System.nanoTime()))
        r.setSeed(nanoTime())
    }

    fun notReported(r: SecureRandom, n: Long, bytes: ByteArray) {
        r.setSeed(n)
        r.setSeed(bytes)
        r.setSeed(n + 1)
        r.setSeed(-n)
        r.setSeed(seed())
        r.setSeed("abc".toByteArray())
        r.setSeed(byteArrayOf(1, n.toByte()))
        r.setSeed(System.currentTimeMillis() + 1)
        r.setSeed(System.nanoTime().toLong())
        r.setSeed(r.nextLong())
        r.nextBytes(byteArrayOf(1))
    }

    fun nanoTime(): Long = 0
    fun seed(): Long = 1
}

class Twice(val r: SecureRandom = SecureRandom()) {
    init {
        r.setSeed(1)
    }
}
