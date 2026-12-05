package c45

class DependencyCollector

inline fun <reified T> newInstance(): T = T::class.java.newInstance()

private fun dependencyCollector(): DependencyCollector {
    abstract class DependencyCollectorCreator {
        abstract val dependencyCollector: DependencyCollector
    }
    return newInstance<DependencyCollectorCreator>().dependencyCollector
}
