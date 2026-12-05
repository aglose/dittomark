package c44

import t21.org.gradle.kotlin.dsl.Foo
import t21.org.gradle.kotlin.dsl.provideDelegate // this line specifically should not be reported

class DumpVersionProperties {
    private val dumpVersionProperties by Foo()
}
