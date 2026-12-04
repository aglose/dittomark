package app.pkg

import android.os.Parcel
import android.os.Parcelable
import app.pkg.other.PlainParent

class Mixed : PlainParent(), Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
}

class MixedNested : PlainParent.NestedPlain(), Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
}
