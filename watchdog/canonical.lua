-- (c) Cartesi and individual authors (see AUTHORS)
-- SPDX-License-Identifier: Apache-2.0 (see LICENSE)

--- Canonical execution: where it may start, and advancing a checkpoint
--- through the application's L1 inputs up to a block. `init`, `tick`, and
--- `replay` share it.

local errors = require("watchdog.errors")

local canonical = {}

--- A trusted starting point from outside the state directory: the stored
--- machine `dir` said to have consumed every input through `block`. Returns
--- `{ dir, block, input_count, external, template }`. The count is pinned at a
--- block the RPC holds as safe; when no input precedes the block, the machine
--- must be the application's template, whose on-chain hash is `template`.
function canonical.trusted_start(l1, dir, block)
    l1:require_safe_head(block)
    local input_count = l1:input_count_at(block)
    return {
        dir = dir,
        block = block,
        input_count = input_count,
        external = true,
        template = input_count == 0 and l1:template_hash() or nil,
    }
end

--- Fail unless `root`, the root of an external start's contents, is the one
--- its hash tree stores, which catches damage outside the pages that tree
--- marks dirty, and is the template's when it must be, so an image from
--- other source or another network cannot start a canonical history.
function canonical.check_start(machine, start, root)
    if root ~= machine.root_hash(start.dir) then
        errors.operator("stored machine %s fails hash-tree verification: its contents do not hash to the root "
            .. "it stores", start.dir)
    end
    if start.template and root ~= start.template then
        errors.operator("no input precedes block %d, so the machine at %s must be the application's template, "
            .. "but its root hash differs from the on-chain template hash", start.block, start.dir)
    end
end

--- Advance `from` ({ dir, block, input_count }) to block `to_block` in
--- `working_dir`. Returns the input count through `to_block`, or, when the
--- machine reaches a fixed point, `stop` = { status, input_index,
--- input_block } for the input that stopped it; nothing after it can run.
--- A stop comes with `close_error` when the machine could not be closed:
--- `working_dir` is then not a machine to keep.
function canonical.advance(machine, l1, from, to_block, working_dir)
    l1:require_safe_head(to_block)
    local executor = machine.open(from.dir, working_dir, from.external)
    local ok, result = pcall(function()
        if from.external then
            canonical.check_start(machine, from, executor.root)
        end
        local stop
        local count = l1:inputs(from.block + 1, to_block, from.input_count, function(input)
            local status = executor:advance(input.raw)
            if status.kind ~= "accepted" and status.kind ~= "rejected" then
                stop = { status = status, input_index = input.index, input_block = input.block_number }
                return false
            end
        end)
        return { input_count = count, stop = stop }
    end)
    -- Closing raises when the machine cannot save its state; the failure
    -- that stopped the advance is reported first. A stop is a fact about the
    -- canonical machine that a failed close does not undo, so it is returned.
    local closed, close_err = pcall(executor.close, executor)
    if not ok then
        error(result, 0)
    end
    if not closed then
        if not result.stop then
            error(close_err, 0)
        end
        result.close_error = close_err
    end
    return result
end

return canonical
