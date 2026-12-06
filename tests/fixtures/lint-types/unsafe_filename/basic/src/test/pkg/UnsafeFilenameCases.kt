package test.pkg

import android.database.Cursor
import android.provider.OpenableColumns
import java.io.File

class MyFile(parent: File, child: String) : File(parent, child)

const val DISPLAY_NAME_COL = "_display_name"

class UnsafeFilenameCases {
    fun badOpenableColumns(cursor: Cursor, dir: File) {
        val idx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
        val name = cursor.getString(idx)
        File(dir, name)
    }

    fun badGetColumnIndexOrThrow(cursor: Cursor) {
        val idx = cursor.getColumnIndexOrThrow("_display_name")
        val name = cursor.getString(idx)
        File(name)
    }

    fun badInlineIndex(cursor: Cursor, dir: File) {
        val name = cursor.getString(cursor.getColumnIndex("_display_name"))
        File(dir, name)
    }

    fun badFullyInline(cursor: Cursor, dir: File) {
        File(dir, cursor.getString(cursor.getColumnIndex("_display_name")))
    }

    fun badConstCol(cursor: Cursor, dir: File) {
        val idx = cursor.getColumnIndex(DISPLAY_NAME_COL)
        val name = cursor.getString(idx)
        File(dir, name)
    }

    fun badTwoFileCalls(cursor: Cursor, dir: File) {
        val idx = cursor.getColumnIndex("_display_name")
        val name = cursor.getString(idx)
        File(dir, name)
        File(dir, name)
    }

    fun badFileSubclass(cursor: Cursor, dir: File) {
        val idx = cursor.getColumnIndex("_display_name")
        val name = cursor.getString(idx)
        MyFile(dir, name)
    }

    fun goodOtherColumn(cursor: Cursor, dir: File) {
        val idx = cursor.getColumnIndex("_id")
        val name = cursor.getString(idx)
        File(dir, name)
    }

    fun goodSanitizedByReceiver(cursor: Cursor, dir: File) {
        val idx = cursor.getColumnIndex("_display_name")
        val name = cursor.getString(idx)
        val safe = name.replace("/", "")
        File(dir, safe)
    }

    fun goodReceiverCallBeforeFile(cursor: Cursor, dir: File) {
        val idx = cursor.getColumnIndex("_display_name")
        val name = cursor.getString(idx)
        name.trim()
        File(dir, name)
    }

    fun goodPassedToHelperBeforeFile(cursor: Cursor, dir: File) {
        val idx = cursor.getColumnIndex("_display_name")
        val name = cursor.getString(idx)
        checkName(name)
        File(dir, name)
    }

    fun goodSanitizedInline(cursor: Cursor, dir: File) {
        val idx = cursor.getColumnIndex("_display_name")
        val name = cursor.getString(idx)
        File(dir, sanitize(name))
    }

    private fun checkName(s: String) {}
    private fun sanitize(s: String): String = s
}
