package p

import android.database.sqlite.SQLiteDatabase
import android.database.sqlite.SQLiteDatabase as Db
import android.database.sqlite.SQLiteOpenHelper
import android.content.Context

class Helper(context: Context, private val stored: SQLiteDatabase) : SQLiteOpenHelper(context, "n", null, 1) {
    private val field: SQLiteDatabase? = null

    override fun onCreate(db: SQLiteDatabase?) {
        db?.execSQL("CREATE TABLE a (b STRING)")
        db!!.execSQL("CREATE TABLE a (b STRING)")
        stored.execSQL("CREATE TABLE a (b STRING)")
        field?.execSQL("CREATE TABLE a (b STRING)")
        (writableDatabase as SQLiteDatabase).execSQL("CREATE TABLE a (b STRING)")
        val local: android.database.sqlite.SQLiteDatabase = stored
        local.execSQL("CREATE TABLE a (b STRING)")
        val alias: Db = stored
        alias.execSQL("CREATE TABLE a (b STRING)")
    }

    override fun onUpgrade(db: SQLiteDatabase, oldVersion: Int, newVersion: Int) {}

    fun other(db: Other) {
        db.execSQL("CREATE TABLE a (b STRING)")
    }
}

class Other {
    fun execSQL(sql: String) {}
}
