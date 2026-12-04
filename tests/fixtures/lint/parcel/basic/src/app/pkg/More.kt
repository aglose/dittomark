package app.pkg

import android.os.Parcel
import android.os.Parcelable
import android.view.View
import app.pkg.other.OtherParent

class CompanionWithField : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    companion object Factory : Parcelable {
        val CREATOR: Parcelable.Creator<CompanionWithField>? = null
        override fun describeContents() = 0
        override fun writeToParcel(dest: Parcel, flags: Int) {}
    }
}

class Getter : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    companion object {
        val CREATOR: Parcelable.Creator<Getter>? get() = null
    }
}

class Delegated : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    companion object {
        val CREATOR: Parcelable.Creator<Delegated>? by lazy { null }
    }
}

interface IfaceJvm : Parcelable {
    companion object {
        @JvmField val CREATOR: Parcelable.Creator<IfaceJvm>? = null
    }
}
class ViaIfaceJvm : IfaceJvm {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
}

interface IfacePlain : Parcelable {
    companion object {
        val CREATOR: Parcelable.Creator<IfacePlain>? = null
    }
}
class ViaIfacePlain : IfacePlain {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
}

class SavedState2(p: Parcelable) : View.BaseSavedState(p)

class FromOther : OtherParent()

@kotlinx.parcelize.Parcelize
class FqParcelize : Parcelable

@kotlinx.android.parcel.Parcelize
class OldParcelize : Parcelable

class FieldAnnotated : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    companion object {
        @field:JvmField
        val CREATOR: Parcelable.Creator<FieldAnnotated>? = null
    }
}

class Fq : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    companion object {
        @kotlin.jvm.JvmField
        val CREATOR: Parcelable.Creator<Fq>? = null
    }
}

class WithInnerCreator : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    companion object {
        val CREATOR: Parcelable.Creator<WithInnerCreator>? = null
    }
    class CREATOR
}
