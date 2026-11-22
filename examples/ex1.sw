(mod ex1
	(use stdio.h)
	(link
		addition
		add_one
		sub
		greater
		print_n
		print_array
	)

	(fn ex1 () i32
		(
			(var a i32 2)
			(call add_one (-> a))
			(call printf "add: %d\n" (call addition 74 a))
			(call printf "sub: %d\n" (call sub 7 5))
			(call greater 0 3)
			(call print_n 10)
			(call printf "-----------------\n")

			(var arr (matrix i32 5) (init 1 2 3 4 5))

			(call print_array arr 5)
		)
	)

	(fn sub ( (a i32) (b i32) ) i32
		(
			(var res i32 (- a b))
			(ret res)
		)
	)

)

(mod adder
   	(fn addition ( (a i32) (b i32) ) i32
		(
			(ret (+ a b))
		)
	)

	(fn add_one ( (a ->i32) ) void
		(
			(+= (<- a) 1)
		)
	)
)

(mod greater
	(use stdio.h)

	(fn greater ( (a i32) (b i32) ) void
		(
			(if (< a b)
				(
					(^= a b)
					(^= b a)
					(^= a b)
				)
				()
			)

			(call printf "%d is greater than %d\n" a b)
		)
	)
)

(mod n_printer
	(use stdio.h)

	(fn print_n ( (n u32) ) void
		(
			(var i u32 0)

			(while (< i n)
				(
					(call printf "%d\n" i)

					(if (== i 4) ( (goto marco) ) () )

					(+= i 1)
				)
			)

			(label marco)
		)
	)

	(fn print_array ( (arr ->i32) (size u64) ) void
		(
			(var i u64 0)
			(while (< i size) (
				(var item i32 ([] arr i))
				(call printf "%d at %ld\n" item i)
				(+= i 1)
			))
		)
	)
)

(mod structures
	(enum State
		(Start)
		(Pending 2)
		(End)
	)

	(fn define () void
		(
			(var s State Start)
		)
	)
)
