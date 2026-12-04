package p

import android.database.sqlite.SQLiteDatabase

class Tables {
    fun create(db: SQLiteDatabase, table: String, column: String = "x\ny", type: String = "TEXT") {
        db.execSQL("CREATE TABLE $table (body STRING)")
        db.execSQL("CREATE TABLE ${table} (body STRING)")
        db.execSQL("CREATE TABLE " + table + " (body STRING)")
        db.execSQL("CREATE TABLE t ($column STRING)")
        db.execSQL("CREATE TABLE t (body $type)")
        db.execSQL("CREATE TABLE t (body STR${type}ING)")
        db.execSQL("CREATE TABLE t (body ${type}STRING)")
        db.execSQL("CREATE TABLE t (body STRING${type})")
        db.execSQL(table + "CREATE TABLE t (body STRING)")
        db.execSQL("$table")
        listOf(1).forEach { x -> db.execSQL("CREATE TABLE $table$x (body STRING)") }
        fun local(name: String) {
            db.execSQL("CREATE TABLE $name (body STRING)")
            db.execSQL("CREATE TABLE $table (body STRING)")
        }
    }
}
