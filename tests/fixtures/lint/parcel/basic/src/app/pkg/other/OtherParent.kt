package app.pkg.other

import android.os.Parcel
import android.os.Parcelable

open class OtherParent : Parcelable {
    override fun describeContents() = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {}
    companion object {
        val CREATOR: Parcelable.Creator<OtherParent>? = null
    }
}
