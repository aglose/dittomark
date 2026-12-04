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

fun unsupported(): Nothing = throw UnsupportedOperationException()
fun inferred() = throw UnsupportedOperationException()
fun fail(msg: String) { println(msg) }

class Writes : Base() {
    override fun insert(uri: Uri, values: ContentValues?): Uri? {
        println(values)
        return uri
    }
}

class Never : Base() {
    override fun insert(uri: Uri, values: ContentValues?): Uri? = unsupported()
}

class Fails : Base() {
    override fun insert(uri: Uri, values: ContentValues?): Uri? {
        fail("no")
    }
}

class Inferred : Base() {
    override fun insert(uri: Uri, values: ContentValues?): Uri? = inferred()
}
