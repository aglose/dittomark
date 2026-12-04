package p

import android.database.sqlite.SQLiteDatabase

class Schema {
    fun onCreate(db: SQLiteDatabase) {
        db.execSQL("CREATE TABLE notes (id INTEGER PRIMARY KEY, body STRING)")
        db.execSQL("CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT)")
        db.execSQL("ALTER TABLE notes ADD COLUMN title STRING")
        db.execSQL("ALTER TABLE notes ADD COLUMN title TEXT")
        db.execSQL("create table notes (body STRING)")
        db.execSQL(" CREATE TABLE notes (body STRING)")
        db.execSQL("DROP TABLE notes -- STRING")
        db.execSQL("CREATE TABLE notes (body STRINGS)")
        db.execSQL("CREATE TABLE notes (body MYSTRING)")
        db.execSQL("CREATE TABLE notes (body STRING_1)")
        db.execSQL("CREATE TABLE notes (_STRING STRING)")
        db.execSQL("CREATE TABLE notes (b STRING)", arrayOf<Any>())
        db.execSQL("CREATE TABLE notes (b éSTRING)")
        db.execSQL("CREATE TABLE notes (b STRING)é")
        db.execSQL("CREATE TABLE notes(b STRING)")
        db.execSQL("CREATE TABLE STRING")
        db.execSQL("CREATE TABLE x (\nb STRING)")
        db.execSQL("CREATE TABLE x (b STRING)\r")
        db.execSQL("CREATE TABLE x (b STRING) ")
        db.execSQL("CREATE TABLE x (b STRING)")
        db.execSQL("""CREATE TABLE x (b STRING)""")
        db.execSQL("""
            CREATE TABLE x (b STRING)
        """)
        db.execSQL(("CREATE TABLE x (b STRING)"))
        db.execSQL("CREATE TABLE x (" + "b STRING)")
        db.execSQL("CREATE TABLE x (${"b STRING"})")
        db.execSQL("CREATE TABLE x (b STRING" + ")")
        db.execSQL("CREATE TABLE x (b STRING\t)")
    }
}
