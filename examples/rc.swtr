(macro rc
	(
		(new @name @type @value)
		(
			(var @name (-> Rc) (cast (-> Rc) (call malloc (size Rc))))
			(= (. (<- @name) value) (call malloc (size @type)))
			(= (<- (cast (-> @type) (. (<- @name) value))) @value)
			(= (. (<- @name) count) 1)
		)
	)
	(
		(clone @name @rc)
		(
			(var @name (-> Rc) [rc grab @rc])
		)
	)
	(
		(set @name @type @value)
		(
			(= (<- (cast (-> @type) (. (<- @name) value))) @value)
		)
	)
	(
		(get @name @type)
		(
			(<- (cast (-> @type) (. (<- @name) value)))
		)
	)
	(
		(grab @name)
		(
			(..
				(+= (. (<- @name) count) 1)
				(@name)
			)
		)
	)
	(
		(release @name)
		(
			(-= (. (<- @name) count) 1)

			(if (&& @name (== (. (<- @name) count) 0))
				{
					(call free (. (<- @name) value))
					(call free @name)
				}
				{}
			)

			(= @name NULL)
		)
	)
)

(mod rc
	(sysuse stdio.h)
	(sysuse stdlib.h)

	(struct Rc
		(value (-> void))
		(count size_t)
	)

	(fn rc () i32
		{
			[rc new mine i32 5]
			[rc clone number0 mine]
			[rc release mine]
			[rc release number0]

			(if (! number0)
				{
					(call printf "number0 is null")
				}
				{
					(call printf "number0: %d\ncount: %ld\n" [rc get number0 i32] (. (<- number0) count))
				}
			)

			(var number1 (-> i32) [new i32])
			[new number3 i32]
			[new number4 i32 3]

			[for (var i i8 0) (< i 10) (+= i 1)
				{
					(call printf "%d\n" i)
				}
			]

			(ret 0)
		}
	)
)
