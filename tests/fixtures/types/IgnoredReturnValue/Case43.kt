package c43

fun test(db: Database, sql: String) {
    db.run {
        insert(sql) // Should be detected
    }
}

annotation class CheckResult

class Database {
    @CheckResult
    fun insert(query: String): Insert = TODO()
}

class Insert {
    fun execute(): Int = TODO()
}
