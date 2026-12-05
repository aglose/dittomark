package c44

fun test(db: Database, sql: String) {
    db.let {
        it.insert(sql) // Should be detected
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
