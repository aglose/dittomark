package c42

class TestConfig(val foo: String, vararg pairs: Pair<String, Any>) : Config {
    val values: Map<String, Any> = mapOf(*pairs)
}
