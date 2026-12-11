-- (c) Cartesi and individual authors (see AUTHORS)
-- SPDX-License-Identifier: Apache-2.0 (see LICENSE)

--- The canonical Cartesi Machine, driven in-process with the rollup host
--- semantics of the sling node and the CLI's epoch driver
--- (docs/cartesi-machine.md#rollup-host-semantics).

local errors = require("watchdog.errors")

local machine = {}

--- Guest console output goes to the watchdog's stderr: a dying guest's last
--- words are incident evidence.
local RUNTIME = { console = { output_destination = "to_stderr" } }

--- A load takes the stored hash tree's word for the root. This one discards
--- the tree, so the root is computed from the machine's contents
--- (docs/cartesi-machine.md#hashing).
local REBUILD = { console = RUNTIME.console, clear_hash_tree = true }

function machine.new(cartesi)
    cartesi = cartesi or require("cartesi")

    local SHARING_ALL = cartesi.SHARING_ALL
    local SHARING_NONE = cartesi.SHARING_NONE
    local HALT = cartesi.HTIF_DEV_HALT
    local YIELD = cartesi.HTIF_DEV_YIELD
    local MANUAL = cartesi.HTIF_YIELD_CMD_MANUAL
    local RX_ACCEPTED = cartesi.HTIF_YIELD_MANUAL_REASON_RX_ACCEPTED
    local RX_REJECTED = cartesi.HTIF_YIELD_MANUAL_REASON_RX_REJECTED
    local TX_EXCEPTION = cartesi.HTIF_YIELD_MANUAL_REASON_TX_EXCEPTION
    local TX_REPORT = cartesi.HTIF_YIELD_AUTOMATIC_REASON_TX_REPORT

    local api = {}

    --- An exception's payload is evidence only. The emulator clamps the
    --- length a guest declares to the TX buffer, so the read cannot fail.
    local function exception_message(m)
        local _, _, data = m:receive_cmio_request()
        return data
    end

    --- Where a machine at rest stands, from register reads only, in the
    --- step's order (sling's `MachineStf::terminal_fixed` and
    --- `manual_yield_reason`, sling/node/src/engine/machine_stf.rs): a pending
    --- yield, classified by
    --- tohost's device, command and reason, then a halt, then an exhausted
    --- budget. The emulator's break reason ranks a halt first; only a preset
    --- image sets both flags. `accepted` alone can take another request.
    local function status(m)
        if m:read_reg("iflags_Y") ~= 0 then
            local dev = m:read_reg("htif_tohost_dev")
            local cmd = m:read_reg("htif_tohost_cmd")
            local reason = m:read_reg("htif_tohost_reason")
            if dev == YIELD and cmd == MANUAL then
                if reason == RX_ACCEPTED then
                    return { kind = "accepted" }
                elseif reason == RX_REJECTED then
                    return { kind = "rejected" }
                elseif reason == TX_EXCEPTION then
                    return { kind = "exception", message = exception_message(m) }
                end
            end
            return { kind = "unexpected_yield", dev = dev, cmd = cmd, reason = reason }
        end
        if m:read_reg("iflags_H") ~= 0 then
            -- After an input delivered to a preset halted machine, tohost
            -- still holds the yield header, which carries no exit code.
            local exit_code
            if m:read_reg("htif_tohost_dev") == HALT then
                exit_code = m:read_reg("htif_tohost_data") >> 1
            end
            return { kind = "halted", exit_code = exit_code }
        end
        if not math.ult(m:read_reg("mcycle"), m:read_reg("imcyclemax")) then
            return { kind = "mcycle_overflow" }
        end
        return { kind = "running" }
    end

    local function describe(st)
        if st.kind == "halted" then
            return st.exit_code and ("halt with exit code " .. st.exit_code) or "halt"
        elseif st.kind == "exception" then
            return string.format("exception %q", tostring(st.message))
        elseif st.kind == "unexpected_yield" then
            return string.format("unexpected yield (dev %s, cmd %s, reason %s)", tostring(st.dev), tostring(st.cmd),
                tostring(st.reason))
        end
        return st.kind
    end
    api.describe = describe

    --- Run until the machine stops for good or yields manually, passing each
    --- automatic yield's reason and data to `on_automatic`.
    local function run_to_stop(m, on_automatic)
        while true do
            local reason = m:run(cartesi.MCYCLE_MAX)
            if reason == cartesi.BREAK_REASON_HALTED
                or reason == cartesi.BREAK_REASON_YIELDED_MANUALLY
                or reason == cartesi.BREAK_REASON_MCYCLE_OVERFLOW
            then
                return
            elseif reason == cartesi.BREAK_REASON_YIELDED_AUTOMATICALLY then
                if on_automatic then
                    local _, yield_reason, data = m:receive_cmio_request()
                    on_automatic(yield_reason, data)
                end
            elseif reason ~= cartesi.BREAK_REASON_YIELDED_SOFTLY
                and reason ~= cartesi.BREAK_REASON_CONSOLE_OUTPUT
            then
                -- At the MCYCLE_MAX target, with a console that neither
                -- buffers output nor reads input, v0.23 returns no other
                -- reason: a new one is a tripwire.
                error("machine run stopped for unexpected break reason " .. tostring(reason))
            end
        end
    end

    local function load(dir, sharing, runtime)
        local m = cartesi.new()
        local ok, err = pcall(m.load, m, dir, runtime or RUNTIME, sharing)
        if not ok then
            errors.operator("cannot load stored machine %s: %s", dir, tostring(err))
        end
        return m
    end

    local function require_accepted(m, dir)
        local st = status(m)
        if st.kind ~= "accepted" then
            errors.operator("stored machine %s is at %s, not waiting for an input", dir, describe(st))
        end
    end

    --- Copy a stored machine cheaply (reflinks where the filesystem allows).
    function api.clone(from_dir, to_dir)
        cartesi.new():clone_stored(from_dir, to_dir)
    end

    --- Make `from_dir` durable and atomically publish it as `to_dir`.
    function api.publish(from_dir, to_dir)
        local m = cartesi.new()
        m:sync_stored(from_dir)
        m:rename_stored(from_dir, to_dir)
    end

    --- The root hash a stored machine's hash tree holds.
    function api.root_hash(dir)
        local m = load(dir, SHARING_NONE)
        local root = m:get_root_hash()
        m:destroy()
        return root
    end

    --- Make a stored machine directory durable in place.
    function api.sync(dir)
        cartesi.new():sync_stored(dir)
    end

    --- The state range a user label names: a flash drive or NVRAM.
    function api.resolve_range(config, label)
        local found
        for _, kind in ipairs({ "flash_drive", "nvram" }) do
            for _, range in ipairs(config[kind] or {}) do
                if range.label == label then
                    if found then
                        errors.operator("label %q names more than one memory range", label)
                    end
                    found = { start = range.start, length = range.length }
                end
            end
        end
        if not found then
            errors.operator("no flash drive or NVRAM carries the label %q", label)
        end
        return found
    end

    --- Send a response the machine must take, failing loud on the silent no-op
    --- the references carry on from (docs/cartesi-machine.md#rollup-host-semantics).
    --- Callers send only at a yield `status` reads as accepted, and only delivery
    --- clears iflags.Y, so the assert sees a no-op only where iflags.Y was set.
    local function deliver(m, reason, data, revert_root)
        m:send_cmio_response(reason, data, revert_root)
        assert(m:read_reg("iflags_Y") == 0, "the machine did not take the cmio response")
    end

    local function inspect_state(m)
        deliver(m, cartesi.HTIF_YIELD_REASON_INSPECT_STATE, "state")
        local reports = {}
        run_to_stop(m, function(reason, data)
            if reason == TX_REPORT then
                reports[#reports + 1] = data
            end
        end)
        local st = status(m)
        if st.kind ~= "accepted" then
            errors.operator("inspect query 'state' ended at %s", describe(st))
        end
        if #reports ~= 1 then
            errors.operator("inspect query 'state' produced %d reports; the contract is exactly one", #reports)
        end
        return reports[1]
    end

    --- The application state bytes of a stored machine that waits for an
    --- input. The machine is opened privately, so the inspect query and any
    --- other execution here never reach the stored files.
    function api.state_bytes(dir, source)
        local m = load(dir, SHARING_NONE)
        require_accepted(m, dir)
        local bytes
        if source.kind == "range" then
            local range = api.resolve_range(m:get_initial_config(), source.label)
            bytes = m:read_memory(range.start, range.length)
        else
            bytes = inspect_state(m)
        end
        m:destroy()
        return bytes
    end

    --- Fail unless a stored machine waits for an input and can yield the
    --- state source: the label resolves, or the inspect query answers.
    function api.check_source(dir, source)
        local m = load(dir, SHARING_NONE)
        require_accepted(m, dir)
        if source.kind == "range" then
            api.resolve_range(m:get_initial_config(), source.label)
        else
            inspect_state(m)
        end
        m:destroy()
    end

    --- Lowercase hex SHA-256, matching the sequencer's digest route.
    function api.sha256(bytes)
        return (cartesi.sha256(bytes):gsub(".", function(c)
            return string.format("%02x", c:byte())
        end))
    end

    --- An executor advances a private working clone of `head_dir` in place.
    --- Each input snapshots the working directory first (`<working>.revert`)
    --- and a rejection renames the snapshot back: the clone family of the
    --- CLI's `--revert-mode=stored`, without its syncs. `work/` is scratch,
    --- and only a published head is durable.
    local Executor = {}
    Executor.__index = Executor

    --- An `external` head is one the watchdog did not publish: the clone's
    --- hash tree is rebuilt in place, as sling rebuilds its template's, and
    --- `executor.root` is the root of its contents.
    function api.open(head_dir, working_dir, external)
        api.clone(head_dir, working_dir)
        local m = load(working_dir, SHARING_ALL, external and REBUILD or RUNTIME)
        require_accepted(m, head_dir)
        return setmetatable({
            m = m,
            working = working_dir,
            snapshot = working_dir .. ".revert",
            root = external and m:get_root_hash() or nil,
        }, Executor)
    end

    --- Feed one raw EvmAdvance input. Returns the resulting status: `accepted`,
    --- `rejected` (state restored), or a fixed point left in place.
    function Executor:advance(input)
        local m = self.m
        local revert_root = m:get_root_hash()
        m:destroy()
        m:clone_stored(self.working, self.snapshot)
        m:load(self.working, RUNTIME, SHARING_ALL)
        deliver(m, cartesi.HTIF_YIELD_REASON_ADVANCE_STATE, input, revert_root)
        run_to_stop(m)
        local st = status(m)
        if st.kind == "rejected" then
            m:destroy()
            m:remove_stored(self.working)
            m:rename_stored(self.snapshot, self.working)
            m:load(self.working, RUNTIME, SHARING_ALL)
            local restored = m:get_root_hash()
            assert(restored == revert_root, "restored snapshot does not match the input's revert root hash")
        else
            -- Accepted state is committed; a fixed point is permanent, so its
            -- pre-input snapshot is never needed again.
            m:remove_stored(self.snapshot)
        end
        return st
    end

    --- Reading the root first hashes the pages the last input wrote. A
    --- stored tree rehashes the pages it marks dirty on the next load, so its
    --- root follows damage to them; this leaves only the write TLB's dirty.
    function Executor:close()
        self.m:get_root_hash()
        self.m:destroy()
    end

    return api
end

return machine
