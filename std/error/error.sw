(macro is_valid
	(
		(@var @path)
		(
			(if (@var)
				@path
				{}
			)
		)
	)
	(
		(@var @true_path @false_path)
		(
			(if @var
				@true_path
				@false_path
			)
		)
	)
)

(macro is_invalid
	(
		(@var @path)
		(
			(if (! @var)
				@path
				{}
			)
		)
	)
	(
		(@var @true_path @false_path)
		(
			(if (! @var)
				@true_path
				@false_path
			)
		)
	)
)
