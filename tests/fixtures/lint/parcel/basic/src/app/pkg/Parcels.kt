package app.pkg

import android.os.Parcel
import android.os.Parcelable
import kotlinx.parcelize.Parcelize

class NoCreator : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
}

class WithJvmField : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    companion object {
        @JvmField
        val CREATOR = object : Parcelable.Creator<WithJvmField> {
            override fun createFromParcel(p: Parcel) = WithJvmField()
            override fun newArray(size: Int) = arrayOfNulls<WithJvmField>(size)
        }
    }
}

class WithoutJvmField : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    companion object {
        val CREATOR: Parcelable.Creator<WithoutJvmField> = TODO()
    }
}

open class NamedCompanion : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    companion object CREATOR : Parcelable.Creator<NamedCompanion> {
        override fun createFromParcel(p: Parcel) = NamedCompanion()
        override fun newArray(size: Int) = arrayOfNulls<NamedCompanion>(size)
    }
}

class NestedObject : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    object CREATOR : Parcelable.Creator<NestedObject> {
        override fun createFromParcel(p: Parcel) = NestedObject()
        override fun newArray(size: Int) = arrayOfNulls<NestedObject>(size)
    }
}

class MemberField : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    val CREATOR: Parcelable.Creator<MemberField>? = null
}

class Lateinit : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    companion object {
        lateinit var CREATOR: Parcelable.Creator<Lateinit>
        private val other = 1
    }
}

@Parcelize
class Parcelized(val x: Int) : Parcelable

@Parcelize
sealed class SealedP : Parcelable
class SealedChild : SealedP()
data class SealedChild2(val x: Int) : SealedP()

@Parcelize
abstract class AbstractP : Parcelable
class AbstractChild : AbstractP()

sealed class SealedNoP : Parcelable
class SealedNoPChild : SealedNoP()

abstract class Abs : Parcelable
interface IP : Parcelable
class ViaIface : IP {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
}

object Obj : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
}

class Outer {
    class Inner : android.os.Parcelable {
        override fun describeContents() = 0
        override fun writeToParcel(dest: Parcel, flags: Int) {}
    }
    companion object : Parcelable {
        override fun describeContents() = 0
        override fun writeToParcel(dest: Parcel, flags: Int) {}
    }
}

enum class E : Parcelable {
    A, B;
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
}

val anon = object : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
}

class Span : android.text.ParcelableSpan {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    override fun getSpanTypeId() = 0
}

open class ParentWithCreator : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    companion object {
        val CREATOR: Parcelable.Creator<ParentWithCreator> = TODO()
    }
}
class ChildOfCreator : ParentWithCreator()

open class ParentJvm : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    companion object {
        @JvmField val CREATOR: Parcelable.Creator<ParentJvm> = TODO()
    }
}
class ChildOfJvm : ParentJvm()

class ChildOfNamed : NamedCompanion()
