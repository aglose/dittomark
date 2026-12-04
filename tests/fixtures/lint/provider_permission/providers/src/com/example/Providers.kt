package com.example

import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.net.Uri

abstract class Base : ContentProvider() {
    override fun onCreate(): Boolean = true
    override fun query(uri: Uri, projection: Array<String>?, selection: String?, args: Array<String>?, sort: String?): Cursor? = null
    override fun getType(uri: Uri): String? = null
}

class Writes : Base() {
    private val rows = mutableListOf<ContentValues?>()

    override fun insert(uri: Uri, values: ContentValues?): Uri? {
        rows.add(values)
        return uri
    }

    override fun delete(uri: Uri, selection: String?, args: Array<String>?): Int {
        val n = rows.size
        rows.clear()
        return n
    }

    override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<String>?): Int {
        rows.add(values)
        return 1
    }
}

class ReadOnly : Base() {
    override fun insert(uri: Uri, values: ContentValues?): Uri? {
        return null
    }

    override fun delete(uri: Uri, selection: String?, args: Array<String>?): Int {
        throw UnsupportedOperationException()
    }

    override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<String>?): Int {
        return 0
    }
}

class ReadOnlyExpressions : Base() {
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun delete(uri: Uri, selection: String?, args: Array<String>?): Int = throw UnsupportedOperationException()

    override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<String>?): Int = 0
}

class NeverReturns : Base() {
    override fun insert(uri: Uri, values: ContentValues?): Uri? {
        TODO("not supported")
    }

    override fun delete(uri: Uri, selection: String?, args: Array<String>?): Int {
        return error("not supported")
    }

    override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<String>?): Int = TODO()
}

class OneStatement : Base() {
    private val rows = mutableListOf<ContentValues?>()

    override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<String>?): Int {
        return rows.size
    }

    override fun insert(uri: Uri, values: ContentValues?): Uri? {
        return uri
    }

    override fun delete(uri: Uri, selection: String?, args: Array<String>?): Int {
        if (selection == null) return 0 else return 1
    }
}

class NotQuiteLiterals : Base() {
    override fun insert(uri: Uri, values: ContentValues?): Uri? {
        return (null)
    }

    override fun delete(uri: Uri, selection: String?, args: Array<String>?): Int {
        return -1
    }

    override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<String>?): Int {
        return (throw UnsupportedOperationException())
    }
}

class ExpressionBodies : Base() {
    private val rows = mutableListOf<ContentValues?>()

    override fun insert(uri: Uri, values: ContentValues?): Uri? = uri

    override fun delete(uri: Uri, selection: String?, args: Array<String>?): Int = -1

    override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<String>?): Int = rows.size
}

class Overloads : Base() {
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun delete(uri: Uri, selection: String?, args: Array<String>?): Int = 0

    override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<String>?): Int = 0

    fun insert(uri: Uri): Uri = uri

    fun delete(uri: Uri): Int = uri.hashCode()

    fun update(uri: Uri, values: ContentValues?): Int = uri.hashCode()

    fun remove(uri: Uri, selection: String?, args: Array<String>?): Int = uri.hashCode()
}

abstract class WritingBase : Base() {
    override fun insert(uri: Uri, values: ContentValues?): Uri? = uri

    override fun delete(uri: Uri, selection: String?, args: Array<String>?): Int = uri.hashCode()

    override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<String>?): Int = uri.hashCode()
}

class Inherits : WritingBase()

class Bare : Base() {
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun delete(uri: Uri, selection: String?, args: Array<String>?): Int = uri.hashCode()

    override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<String>?): Int = 0
}

class Outer {
    class Nested : Base() {
        override fun insert(uri: Uri, values: ContentValues?): Uri? = null

        override fun delete(uri: Uri, selection: String?, args: Array<String>?): Int = 0

        override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<String>?): Int = uri.hashCode()
    }
}
