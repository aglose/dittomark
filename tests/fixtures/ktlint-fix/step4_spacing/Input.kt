package test.pkg

annotation class Ann1

annotation class Ann2

@Ann1

@Ann2

class Box < T >( x : Int ) {
    fun < A > map ( a : A , b : Int ) : List< A > {
        val v = if (true)1 else 2
        val w = if (false) {
            1
        } else
        {
            2
        }
        val items = listOf < Int > (1, 2)
        return emptyList < A > ()
    }
}
