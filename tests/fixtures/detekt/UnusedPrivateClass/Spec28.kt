private annotation class Test1
private annotation class Test2
private annotation class Test3
private annotation class Test4

@Test1 class Custom(@Test2 param: String) {
    @Test3 val property = ""
    @Test4 fun function() {}
}
