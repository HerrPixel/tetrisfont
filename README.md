# Tetrisfont

Write text as tetris blocks!
This little code snippet was written to obfuscate the names of my colleagues for secret santa.

One can turn a sequence of letters into a long sequence of tetris blocks + rotation + x-coordinate, such that if they the blocks fall down in the sequence with that rotation at that coordinate, the text appears as the final tetris configuration.

Every letter lives in a 8x8 bounding box. Note that the output lives in a `(9 * chars) x 8` box.

Supported are the characters from A-Z (only upper case) and a special character `☆` that I used to pad short names.

(Since this was a quick script, the code is not very nice)

Below you can find the example text `☆TETRISFONT☆`, you might need to resize your viewer to fit the entire text.

```raw
   ##    ######## #######  ######## ######     ####    ####### ######     ####   ###   ## ########    ##
   ##    ######## #######  ######## ##   ##    ####   #######  ######    ##  ##  ####  ## ########    ##
  ####      ##    ###         ##    ##   ##    ####   ##       ##       ##    ## ####  ##    ##      ####
########    ##    #####       ##    ##  ##     ####   ######   ######   ##    ## ##### ##    ##    ########
 ######     ##    #####       ##    ######     ####    ######  ######   ##    ## ## #####    ##     ######
  ####      ##    ###         ##    #####      ####         ## ##       ##    ## ##  ####    ##      ####
 ##  ##     ##    #######     ##    ##  ##     ####    ####### ##        ##  ##  ##  ####    ##     ##  ##
 #    #     ##    #######     ##    ##   #     ####   #######  ##         ####   ##   ###    ##     #    #
```

## How to use

You can install the binary with

```bash
cargo install --git https://github.com/HerrPixel/Tetrisfont
```

Or you can just run the binary directly with

```bash
cargo run -- [Args]
```

The following arguments are supported:

```raw
--sequential
    Outputs the tetris blocks in sequential order (first for char 1, then for char 2 and so on).

    If ommited, outputs them in a random order (that preserves the order in a char but builds all chars simultaniously)

-- simulate
    Instead of outputting the tetris instructions, tries to read instructions from STDIN and displays the resulting tetris picture

    If ommited, it instead reads text from STDIN and outputs a list of tetris instructions that create that text.
```

Note that the programm reads from STDIN, so it's best to pipe into it. Otherwise, input the text and close with `Ctrl + D`.

The output will be in the format of a list of instructions `(block,rotation,coordinate)` where:

- `block` is one of `I`,`L`,`S`,`Z`,`J`,`O`,`T` (the standard tetris blocks)
- `rotation` is one of `None`,`Right`,`Half`,`Left` which describes the rotation of the block
- `coordinate` is a positive number describing the column of the left-most part of the tetris block

At the bottom you can find a table of (`block`,`rotation`) combinations visualized.

## How it works

I assigned each letter a tetris decomposition, for example `A` is:

```raw
  9999
 66  88
66    88
55    77
55    77
12223334
12    34
11    44
```

where each number describes a tetris block.

I then assigned each letter, consisting of tetris blocks, an order on how to build it (this is sequential, I could've done a dependency tree of blocks but opted for the simpler version).

Finally to generate a random order, I keep a list of currently buildable blocks, that gets initialized with the first block for each letter, and keep picking one buildable block at random and add it to the instruction list as well as add its successor to the list of buildable blocks. I do this until the list is exhausted.

In reverse, to turn a list of instructions into a picture, get the lower-left coordinate of the bounding box of the specified piece and place it such that it is above all other pieces in the right column and keep testing downwards if any blocks are hit, i.e. the block comes to rest. Repeat this for all instructions to get the final picture.

For example, for the letter `A`, the output will be:

```raw
L None 0
L Right 1
J None 6
O None 0
J Left 4
S None 0
O None 6
Z None 5
I Right 2
```

Starting with `L None 0`, placing it like a tetris block with the correct orientation and coordinate, we see:

```raw
#
#
##
```

Adding two more instructions, `L Right 1` and `J None 6`, we will see

```raw
####   #
##     #
##    ##
```

Notice that `L Right 1` landed on a block of the first one and therefore ended one block higher.
Continuing until the end of the list, we will finally see:

```raw
  ####
 ##  ##
##    ##
##    ##
##    ##
########
##    ##
##    ##
```

## Blocks with rotation

![TetrisRotations.svg](TetrisRotations.svg)
