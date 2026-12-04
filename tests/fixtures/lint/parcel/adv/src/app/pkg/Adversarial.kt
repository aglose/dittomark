package app.pkg

import android.os.Parcel
import android.os.Parcelable

abstract class C : Parcelable.Creator<Any> {
    override fun createFromParcel(source: Parcel): Any = Any()
    override fun newArray(size: Int): Array<Any?> = arrayOfNulls(size)
}

class Ctor(val CREATOR: C) : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
}

enum class E : Parcelable {
    A, B {
        override fun describeContents() = 1
    };
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
}

@JvmInline
value class V(val x: Int) : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
}

data object D : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
}

class Outer {
    open class Nested
    inner class I : Nested(), Parcelable {
        override fun describeContents() = 0
        override fun writeToParcel(dest: Parcel, flags: Int) {}
    }
}

class FieldTarget : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    companion object {
        @field:JvmField val CREATOR: C? = null
    }
}

class Private : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    companion object {
        private val CREATOR: C? = null
    }
}

class Static : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    companion object {
        @JvmStatic val CREATOR: C? = null
    }
}

class Ctor2(@JvmField val CREATOR: C, var x: Int) : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
}

class Ctor3(CREATOR: C) : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
}

class Shadowing {
    interface Parcelable
    class NotAndroid : Parcelable
}

open class Base : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    companion object {
        @JvmField val CREATOR: C? = null
    }
}

class Lexical {
    open class Base
    class Sub : Base(), Parcelable {
        override fun describeContents() = 0
        override fun writeToParcel(dest: Parcel, flags: Int) {}
    }
}

fun local() {
    class L : Parcelable {
        override fun describeContents() = 0
        override fun writeToParcel(dest: Parcel, flags: Int) {}
    }
}
