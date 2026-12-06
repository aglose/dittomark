package c42

fun test(db: Database, sql: String) {
    with(db) {
        insert(sql) // Should be detected
    }
    with(db) {
        return@with insert(sql) // Should be detected
    }

    with(db) { insert(sql).execute() }
    with(db) { foo(insert(sql)) }
    with(db) { insert(sql) }.execute()
    val x = with(db) { insert(sql) }
}

annotation class CheckResult

class Database {
    @CheckResult
    fun insert(query: String): Insert = TODO()
}

class Insert {
    fun execute(): Int = TODO()
}

fun foo(insert: Insert) {}
