package c1

@Target(AnnotationTarget.VALUE_PARAMETER)
annotation class CustomAnnotation

class Data constructor(@CustomAnnotation val a: Int, @CustomAnnotation val b: Int)
