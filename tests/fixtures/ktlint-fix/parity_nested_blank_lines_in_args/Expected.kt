package test.pkg

fun render(
    item: Item,
    isSelected: Boolean,
) {
    Row(
        title =
            when (item) {
                Item.Public -> stringResource(R.string.screen_create_room_room_access_section_public_option_title_that_is_long)
                is Item.Restricted -> stringResource(R.string.screen_create_room_room_access_section_restricted_option_title)
                Item.Private -> "private"
            },
        content = {
            val a = 1

            fun local() = a

            class Local
            when (item) {
                Item.Public -> {
                    println(a)
                }

                is Item.Restricted -> {
                    println(2)
                }

                else -> {
                    Unit
                }
            }
        },
        trailing = null,
    )
    call(
        object : Listener {
            override fun onA() = Unit

            override fun onB() {
                println("b")
            }

            val x = 1

            val y = 2
        },
        1,
    )
}

class Holder(
    val a: Int,
    val block: () -> Unit = {
        val x = 1

        println(x)
    },
) : Base(
        a,
    ),
    Other<
        Int,
    >
