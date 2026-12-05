package c2

@Target(AnnotationTarget.VALUE_PARAMETER)
annotation class CustomAnnotation

class Data { fun foo(@CustomAnnotation a: Int, @CustomAnnotation b: Int) {} }
