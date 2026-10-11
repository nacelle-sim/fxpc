"""MSFS RPN (behaviour-XML code) -> Lua, for the XLua glue (docs/60 §2 stage 4b/4c).

Vocabulary handled, from the measured token list (docs/archive/01 "Expression vocabulary") plus the
FBW templates' defaults: numbers, variable reads `(L:NAME[, unit])` / `(A:NAME[, unit])`, writes
`(>L:NAME)`, operators `+ - * / % == != < > <= >= and or ! neg abs min max`, `if{ … } els{ … }`.
Anything else raises Unsupported: the caller reports the template use as skipped (never guesses).

Variables are passed through `var_lua(kind, name)`, which returns the Lua expression for a read
(or None if the variable has no X-Plane mapping). Assignments become Lua statements.

MSFS key events `(>K:EVENT)` take their parameter from the stack when there is one (FBW writes
`#ID# (>K:APU_GENERATOR_SWITCH_TOGGLE)`) and none otherwise (`(>K:TOGGLE_ALTERNATOR1)`).
`var_write("K", name)` returns a function of the parameter's Lua expression (or None) that builds
the statement, or None when the event has no mapping.
"""
import html
import re


class Unsupported(Exception):
    pass


_TOKEN = re.compile(r"\((>?)([A-Z]):([^,)]+)(?:,\s*([^)]*))?\)|if\{|els\{|\}|[^\s]+")
BINOPS = {"+": "+", "-": "-", "*": "*", "/": "/", "%": "%", "==": "==", "!=": "~=", "<": "<",
          ">": ">", "<=": "<=", ">=": ">=", "and": "and", "or": "or", "&&": "and", "||": "or"}
COMPARE = {"==", "~=", "<", ">", "<=", ">="}


def tokens(code):
    code = html.unescape(code)
    for m in _TOKEN.finditer(code):
        if m.group(2):
            yield ("var", m.group(1) == ">", m.group(2), m.group(3).strip(), (m.group(4) or "").strip())
        else:
            yield ("op", m.group(0))


def _num(e):
    """Lua expression -> numeric (booleans from comparisons become 0/1)."""
    return f"b2n({e[2:]})" if e.startswith("@b") else e


def _bool(e):
    return e[2:] if e.startswith("@b") else f"({e} ~= 0)"


def translate(code, var_lua, var_write=None):
    """Translate RPN to (statements, value). `value` is a Lua numeric expression or None."""
    stack, stmts = [], []
    toks = list(tokens(code))
    i = 0

    def block(start):
        """Translate tokens until the matching '}' -> (stmts, value, next index)."""
        depth, j = 1, start
        while j < len(toks):
            if toks[j] == ("op", "if{") or toks[j] == ("op", "els{"):
                depth += 1
            elif toks[j] == ("op", "}"):
                depth -= 1
                if depth == 0:
                    break
            j += 1
        if depth:
            raise Unsupported("unbalanced if{/els{")
        sub = " ".join(_detok(t) for t in toks[start:j])
        s, v = translate(sub, var_lua, var_write)
        return s, v, j + 1

    while i < len(toks):
        t = toks[i]
        i += 1
        if t[0] == "var":
            _, write, kind, name, unit = t
            if write:
                if var_write is None:
                    raise Unsupported("assignment in a read-only expression")
                if kind == "K":
                    event = var_write(kind, name)
                    if event is None:
                        raise Unsupported(f"no mapping for key event K:{name}")
                    stmts.append(event(_num(stack.pop()) if stack else None))
                    continue
                if not stack:
                    raise Unsupported(f"assignment to {kind}:{name} with empty stack")
                target = var_write(kind, name)
                if target is None:
                    raise Unsupported(f"no writable mapping for {kind}:{name}")
                stmts.append(f"{target} = {_num(stack.pop())}")
            else:
                e = var_lua(kind, name)
                if e is None:
                    raise Unsupported(f"no mapping for {kind}:{name}")
                stack.append(e)
            continue
        op = t[1]
        if op == "if{":
            cond = stack.pop() if stack else None
            if cond is None:
                raise Unsupported("if{ with empty stack")
            s1, v1, i = block(i)
            s2, v2 = [], None
            if i < len(toks) and toks[i] == ("op", "els{"):
                s2, v2, i = block(i + 1)
            if s1 or s2:
                stmts.append(f"if {_bool(cond)} then " + "; ".join(s1) +
                             (" else " + "; ".join(s2) if s2 else "") + " end")
            if v1 is not None and v2 is not None:
                stack.append(f"(({_bool(cond)}) and {_num(v1)} or {_num(v2)})")
            elif v1 is not None or v2 is not None:
                raise Unsupported("if{ … } leaves a value on only one branch")
            continue
        if "#" in op:
            raise Unsupported(f"unresolved template parameter in {op!r}")
        if re.fullmatch(r"-?\d+(\.\d+)?", op):
            stack.append(op)
        elif op in BINOPS:
            if len(stack) < 2:
                raise Unsupported(f"'{op}' needs two operands")
            b, a = stack.pop(), stack.pop()
            lo = BINOPS[op]
            if lo in ("and", "or"):
                stack.append(f"@b({_bool(a)} {lo} {_bool(b)})")
            elif lo in COMPARE:
                stack.append(f"@b({_num(a)} {lo} {_num(b)})")
            else:
                stack.append(f"({_num(a)} {lo} {_num(b)})")
        elif op in ("!", "not"):
            stack.append(f"@b(not {_bool(stack.pop())})")
        elif op == "neg":
            stack.append(f"(-{_num(stack.pop())})")
        elif op == "abs":
            stack.append(f"math.abs({_num(stack.pop())})")
        elif op in ("min", "max"):
            b, a = stack.pop(), stack.pop()
            stack.append(f"math.{op}({_num(a)}, {_num(b)})")
        else:
            raise Unsupported(f"token {op!r}")
    if len(stack) > 1:
        raise Unsupported(f"{len(stack)} values left on the stack")
    return stmts, (_num(stack[0]) if stack else None)


def _detok(t):
    if t[0] == "op":
        return t[1]
    _, write, kind, name, unit = t
    return f"({'>' if write else ''}{kind}:{name}{', ' + unit if unit else ''})"


def single_var(code):
    """If `code` is just one variable read, return (kind, name); else None."""
    toks = list(tokens(code))
    if len(toks) == 1 and toks[0][0] == "var" and not toks[0][1]:
        return toks[0][2], toks[0][3]
    return None


LUA_PRELUDE = "local function b2n(b) if b then return 1 else return 0 end end\n"
