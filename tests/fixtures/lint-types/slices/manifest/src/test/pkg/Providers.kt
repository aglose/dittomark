package test.pkg

import android.annotation.SuppressLint
import android.app.slice.Slice
import android.app.slice.SliceProvider
import android.content.Intent
import android.net.Uri

class MissingCategoryProvider : SliceProvider() {
    override fun onBindSlice(sliceUri: Uri?): Slice? = null
    override fun onMapIntentToUri(intent: Intent?): Uri = Uri.EMPTY
}

class NoFilterProvider : SliceProvider() {
    override fun onBindSlice(sliceUri: Uri?): Slice? = null
    override fun onMapIntentToUri(intent: Intent?): Uri = Uri.EMPTY
}

class MissingMethodProvider : SliceProvider() {
    override fun onBindSlice(sliceUri: Uri?): Slice? = null
}

class ValidProvider : SliceProvider() {
    override fun onBindSlice(sliceUri: Uri?): Slice? = null
    override fun onMapIntentToUri(intent: Intent?): Uri = Uri.EMPTY
}

class UnregisteredProvider : SliceProvider() {
    override fun onBindSlice(sliceUri: Uri?): Slice? = null
    override fun onMapIntentToUri(intent: Intent?): Uri = Uri.EMPTY
}

@SuppressLint("Slices")
class SuppressedProvider : SliceProvider() {
    override fun onBindSlice(sliceUri: Uri?): Slice? = null
    override fun onMapIntentToUri(intent: Intent?): Uri = Uri.EMPTY
}

class AndroidXSliceProvider : androidx.slice.SliceProvider()
