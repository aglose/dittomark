package com.example.data

import android.content.ContentValues
import android.net.Uri
import com.example.Base

class Stored : Base() {
    override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<String>?): Int = uri.hashCode()

    override fun insert(uri: Uri, values: ContentValues?): Uri? = uri

    override fun delete(uri: Uri, selection: String?, args: Array<String>?): Int = 0
}
