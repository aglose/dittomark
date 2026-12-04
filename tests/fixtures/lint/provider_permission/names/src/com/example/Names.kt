package com.example

import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.net.Uri

abstract class Base : ContentProvider() {
    override fun onCreate(): Boolean = true
    override fun query(uri: Uri, projection: Array<String>?, selection: String?, args: Array<String>?, sort: String?): Cursor? = null
    override fun getType(uri: Uri): String? = null
    override fun delete(uri: Uri, selection: String?, args: Array<String>?): Int = 0
    override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<String>?): Int = 0
}

class OneLine : Base() {
    override fun insert(uri: Uri, values: ContentValues?): Uri? = uri
}

class Dotted : Base() {
    override fun insert(uri: Uri, values: ContentValues?): Uri? = uri
}

class Outer {
    class Inner : Base() {
        override fun insert(uri: Uri, values: ContentValues?): Uri? = uri
    }
}

object Single : Base() {
    override fun insert(uri: Uri, values: ContentValues?): Uri? = uri
}

class Qualified : Base() {
    override fun insert(uri: Uri, values: ContentValues?): Uri? {
        return kotlin.TODO("no")
    }

    override fun delete(uri: Uri, selection: String?, args: Array<String>?): Int {
        return@delete 0
    }

    override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<String>?): Int {
        ((throw UnsupportedOperationException()))
    }
}
