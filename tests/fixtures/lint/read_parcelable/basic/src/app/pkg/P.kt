package app.pkg

import android.os.Bundle
import android.os.Parcel
import android.util.SparseArray

class P(parcel: Parcel) {
    val b = parcel.readBundle()
    val b2 = parcel.readBundle(null)
    val b3 = parcel.readBundle(javaClass.classLoader)
    val b4 = parcel.readBundle((null))

    fun f(p: Parcel?) {
        p?.readBundle()
        p!!.readValue(null)
    }

    fun g(p: Parcel) {
        p.readParcelable<Bundle>(null)
        p.readParcelableArray(null)
        p.readArray(null)
        p.readSparseArray<Any>(null)
        p.readValue(null)
        p.readPersistableBundle()
        p.readPersistableBundle(null)
        p.readParcelable(null, Bundle::class.java)
        p.readBundle(null as ClassLoader?)
        p.readParcelable<Bundle>(
            null
        )
    }

    fun h(o: Any) {
        (o as Parcel).readBundle()
        val cast = o as Parcel
        cast.readValue(null)
        val typed: android.os.Parcel = o
        typed.readBundle()
    }

    fun k(b: Bundle, s: SparseArray<Any>) {
        b.readBundle()
    }

    fun lambda(list: List<Parcel>) {
        list.forEach { x: Parcel -> x.readBundle() }
    }
}

fun Bundle.readBundle() {}

class NotParcel {
    fun readBundle() {}
    fun readValue(x: Any?) {}
    fun use() {
        readBundle()
        this.readValue(null)
    }
}

fun arity(p: Parcel) {
    p.readParcelable<Bundle>()
    p.readBundle(null, null)
    Parcel.obtain().readBundle()
    android.os.Parcel.obtain().readValue(null)
}

fun Parcel.ext() {
    readBundle()
    readValue(null)
    run { readBundle() }
}

fun Parcel.extWithLocal() {
    fun readBundle() {}
    readBundle()
}

fun Parcel.nested() {
    fun inner() = readBundle(null)
    listOf(1).forEach { readValue(null) }
    this.let { readBundle() }
    Bundle().run { readBundle() }
    apply { readBundle() }
}

class Holder(private val parcel: Parcel) {
    private val other: Parcel = parcel
    fun read() {
        parcel.readBundle(null)
        other.readValue(null)
    }
}
