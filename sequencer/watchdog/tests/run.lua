-- (c) Cartesi and individual authors (see AUTHORS)
-- SPDX-License-Identifier: Apache-2.0 (see LICENSE)

--- Watchdog unit tests: every module against fakes at its boundary. The real
--- Cartesi Machine is exercised by tests/e2e.lua. Run from the repository root:
---   lua5.4 sequencer/watchdog/tests/run.lua [name filter]

package.path = "./sequencer/?.lua;./sequencer/?/init.lua;" .. package.path
package.cpath = (os.getenv("CARTESI_WATCHDOG_LUA_DEPS") or "sequencer/.deps/lua") .. "/?.so;" .. package.cpath

local abi = require("watchdog.abi")
local bootstrap = require("watchdog.bootstrap")
local config = require("watchdog.config")
local errors = require("watchdog.errors")
local incident = require("watchdog.incident")
local json = require("watchdog.json").new()
local l1_mod = require("watchdog.l1")
local machine_mod = require("watchdog.machine")
local metrics = require("watchdog.metrics")
local store_mod = require("watchdog.store")
local support = require("watchdog.tests.support")
local tick = require("watchdog.tick")

local runner = support.runner()
local test, eq, raises = runner.test, support.eq, support.raises

local function now()
    return "2026-09-22T12:00:00Z"
end

local function l1_reader(inputs, opts)
    local rpc = support.fake_rpc(inputs, opts)
    return l1_mod.new(rpc, {
        app_address = support.APP,
        chain_id = support.CHAIN_ID,
    }), rpc
end

-- ── abi ───────────────────────────────────────────────────────────────────

test("an external start must hash to the root it stores, at genesis and after inputs", function()
    local canonical = require("watchdog.canonical")
    local machine = support.fake_machine()
    for _, count in ipairs({ 0, 1 }) do
        local start = canonical.trusted_start({
            require_safe_head = function() end,
            input_count_at = function() return count end,
            template_hash = function() return machine.root_hash() end,
        }, "/snapshot", 0)
        eq(start.template ~= nil, count == 0)
        canonical.check_start(machine, start, machine.root_hash())
        raises("operator", "hash-tree verification", function()
            canonical.check_start(machine, start, string.rep("\0", 32))
        end)
    end
end)

test("canonical advance reports the failure that stopped it before a failed close", function()
    local canonical = require("watchdog.canonical")
    local machine = {
        open = function()
            return { close = function() error("close failed", 0) end }
        end,
    }
    local l1 = { require_safe_head = function() end }
    local function advance()
        return canonical.advance(machine, l1, { dir = "/head", block = 0, input_count = 0 }, 1, "/working")
    end
    l1.inputs = function() error("advance failed", 0) end
    raises("internal", "advance failed", advance)
    -- A machine that cannot save its state must not be published.
    l1.inputs = function() return 0 end
    raises("internal", "close failed", advance)
    -- A fixed point already reached is returned, with the close failure.
    machine.open = function()
        return {
            advance = function() return { kind = "halted", exit_code = 7 } end,
            close = function() error("close failed", 0) end,
        }
    end
    l1.inputs = function(_, _, _, first_index, on_input)
        on_input({ raw = "", index = first_index, block_number = 1 })
        return first_index, true
    end
    local advanced = advance()
    eq(advanced.stop.status.kind, "halted")
    eq(advanced.close_error, "close failed")
end)

test("abi decodes an InputAdded log and keeps the raw envelope", function()
    local fixture = dofile("sequencer/watchdog/tests/fixtures/input_added_evm_advance.lua")
    local input = abi.decode_input_added_log(fixture.log)
    eq(input.app_contract, fixture.expected.app_contract)
    eq(input.msg_sender, fixture.expected.msg_sender)
    eq(input.block_number, fixture.expected.block_number)
    eq(input.chain_id, 31337)
    eq(input.index, 3)
    eq(abi.hex_from_bytes(input.payload), fixture.expected.payload_hex)
    eq(abi.decode_evm_advance(input.raw).block_number, 99)
end)

test("abi round-trips the test encoder", function()
    local raw = support.evm_advance({ block = 7, index = 5, payload = "hello" })
    local input = abi.decode_input_added_log(support.input_added_log(raw, 7))
    eq(input.raw, raw)
    eq(input.index, 5)
    eq(input.payload, "hello")
end)

-- ── l1 ────────────────────────────────────────────────────────────────────

local function collect(reader, from, to, first)
    local seen = {}
    local next_index = reader:inputs(from, to, first, function(input)
        seen[#seen + 1] = input
    end)
    return seen, next_index
end

test("l1 yields inputs in order and proves the count", function()
    local reader = l1_reader({
        { block = 3, payload = "a" },
        { block = 5, payload = "b" },
        { block = 9, payload = "c" },
    })
    local seen, next_index = collect(reader, 4, 9, 1)
    eq(#seen, 2)
    eq(seen[1].payload, "b")
    eq(seen[2].index, 2)
    eq(next_index, 3)
end)

test("l1 refuses a gap in InputBox indices", function()
    local reader = l1_reader({ { block = 3 }, { block = 5 }, { block = 9 } }, {
        drop = function(block)
            return block == 5
        end,
    })
    raises("transient", "index 2 where 1 was expected", function()
        collect(reader, 1, 9, 0)
    end)
end)

test("l1 refuses a truncated tail through the pinned count", function()
    local reader = l1_reader({ { block = 3 }, { block = 9 } }, {
        drop = function(block)
            return block == 9
        end,
    })
    raises("transient", "InputBox counts 2 inputs at block 9 but the scan reached index 1", function()
        collect(reader, 1, 9, 0)
    end)
end)

test("l1 refuses an input for another chain as an operator error", function()
    local reader = l1_reader({ { block = 3, chain_id = 1 } })
    raises("operator", "input for chain 1", function()
        collect(reader, 1, 3, 0)
    end)
end)

test("l1 stops early when asked and skips the count", function()
    local reader, rpc = l1_reader({ { block = 3 }, { block = 4 }, { block = 5 } })
    local next_index, stopped = reader:inputs(1, 5, 0, function(input)
        return input.index < 1
    end)
    eq(next_index, 2)
    eq(stopped, true)
    eq(#rpc.calls, 1)
end)

test("l1 counts no inputs before the InputBox exists, but refuses an empty address", function()
    local reader = l1_reader({ { block = 7 } }, { input_box_from = 5 })
    eq(reader:input_count_at(3), 0)
    eq(reader:input_count_at(7), 1)
    reader = l1_reader({}, { input_box_from = 5, input_box_code = "0x" })
    raises("operator", "no contract at the InputBox address", function()
        reader:input_count_at(3)
    end)
end)

test("l1 derives the InputBox from the application and refuses a bad answer", function()
    local reader = l1_reader({})
    eq(reader:input_box_address(), support.INPUT_BOX)
    reader = l1_reader({}, { input_box_word = "0x" .. string.rep("ab", 16) })
    raises("operator", "malformed getInputBox() result", function()
        reader:input_box_address()
    end)
    reader = l1_reader({}, { input_box_revert = true })
    raises("operator", "predates rollups-contracts 3.0.0-alpha.7", function()
        reader:input_box_address()
    end)
end)

test("jsonrpc keeps a JSON-RPC error sent with an HTTP error status", function()
    local jsonrpc = require("watchdog.jsonrpc")
    local http = {
        post = function()
            local body = '{"jsonrpc":"2.0","id":1,"error":{"code":-32602,"message":"range too large"}}'
            return { status = 400, body = body }
        end,
    }
    local _, err = jsonrpc.new(http, json, "http://l1"):get_logs({ from_block = 1, to_block = 2, topics = {} })
    eq(err, "eth_getLogs: HTTP 400: -32602: range too large")
end)

test("http and jsonrpc name no part of a failed request's URL", function()
    local stub_error = "[CURL-EASY][COULDNT_CONNECT] Couldn't connect to server (7)"
    local noop = function() end
    local real = package.loaded.lcurl
    -- luacheck: push ignore 122 (a stub for lcurl, restored below)
    package.loaded.lcurl = {
        easy = function()
            return {
                setopt_post = noop,
                setopt_postfields = noop,
                setopt_timeout = noop,
                perform = function()
                    error(stub_error, 0)
                end,
                close = noop,
            }
        end,
    }
    local client = require("watchdog.http").new()
    package.loaded.lcurl = real
    -- luacheck: pop
    local url = "https://user:PASSWORD@rpc.example/v3/PATHSECRET?key=QUERYSECRET"
    local response, err = client:post(url, "{}", {})
    eq(response, nil)
    eq(err, "POST failed: " .. stub_error)
    eq(select(2, client:get(url)), "GET failed: " .. stub_error)
    local _, rpc_err = require("watchdog.jsonrpc").new(client, json, url):call("eth_chainId", {})
    eq(rpc_err, "eth_chainId: POST failed: " .. stub_error)
end)

test("l1 requires the safe head to reach the target", function()
    local reader = l1_reader({}, { safe_head = 10 })
    reader:require_safe_head(10)
    raises("transient", "safe head 10 is behind target block 11", function()
        reader:require_safe_head(11)
    end)
end)

test("l1 splits log ranges exactly like the shared Rust partition vector", function()
    local vector = json.decode(support.read("sequencer/tests/fixtures/l1_partition_vector.json"))
    for _, scenario in ipairs(vector.scenarios) do
        local failures = {}
        for _, f in ipairs(scenario.fail_ranges) do
            failures[f.from .. ":" .. f.to] = "injected failure"
        end
        local reader, rpc = l1_reader({}, {
            fail = function(lo, hi)
                return failures[lo .. ":" .. hi]
            end,
        })
        local ok = pcall(collect, reader, scenario.start_block, scenario.end_block, 0)
        eq(ok, scenario.expect_ok, scenario.name)
        eq(#rpc.calls, #scenario.expect_calls, scenario.name .. " calls")
        for i, call in ipairs(scenario.expect_calls) do
            eq(rpc.calls[i][1], call[1], scenario.name .. " call " .. i)
            eq(rpc.calls[i][2], call[2], scenario.name .. " call " .. i)
        end
    end
end)

test("l1 orders and refuses logs exactly like the shared Rust log-sort vector", function()
    local log_sort = json.decode(support.read("sequencer/tests/fixtures/l1_partition_vector.json")).log_sort
    local logs = {}
    for i, log in ipairs(log_sort.unsorted) do
        logs[i] = log
    end
    l1_mod.sort_logs(logs)
    eq(#logs, #log_sort.expect_sorted, "sorted length")
    for i, expected in ipairs(log_sort.expect_sorted) do
        for _, field in ipairs({ "blockNumber", "transactionIndex", "logIndex" }) do
            eq(logs[i][field], expected[field], "position " .. i .. " " .. field)
        end
    end
    for _, case in ipairs(log_sort.refuse) do
        raises("transient", "InputAdded log without a valid " .. case.missing, function()
            l1_mod.sort_logs({ case.log })
        end)
    end
end)

-- ── config ────────────────────────────────────────────────────────────────

local function init_env(overrides)
    local env = {
        CARTESI_WATCHDOG_STATE_DIR = "/var/lib/watchdog",
        CARTESI_WATCHDOG_SEQUENCER_URL = "http://sequencer:3000",
        CARTESI_WATCHDOG_BLOCKCHAIN_HTTP_ENDPOINT = "http://l1:8545",
        CARTESI_WATCHDOG_APP_ADDRESS = "0xABCDEFabcdefABCDEFabcdefABCDEFabcdefABCD",
        CARTESI_WATCHDOG_STATE_SOURCE = "range:state",
        CARTESI_WATCHDOG_CM_SNAPSHOT_DIR = "/images/canonical",
        CARTESI_WATCHDOG_CM_SNAPSHOT_SAFE_BLOCK = "0",
    }
    for key, value in pairs(overrides or {}) do
        env[key] = value ~= false and value or nil
    end
    return env
end

test("config reads init settings and normalizes addresses", function()
    local cfg = config.from_init_env(init_env())
    eq(cfg.app_address, "0xabcdefabcdefabcdefabcdefabcdefabcdefabcd")
    eq(cfg.state_source.kind, "range")
    eq(cfg.state_source.label, "state")
    eq(cfg.bootstrap_block, 0)
    eq(cfg.chain_id, nil)
end)

test("config rejects relative paths, bad sources, and missing settings", function()
    raises("operator", "must be an absolute path", function()
        config.from_init_env(init_env({ CARTESI_WATCHDOG_STATE_DIR = "state" }))
    end)
    raises("operator", "`inspect` or `range:<label>`", function()
        config.from_init_env(init_env({ CARTESI_WATCHDOG_STATE_SOURCE = "drive" }))
    end)
    raises("operator", "CARTESI_WATCHDOG_STATE_SOURCE is required", function()
        config.from_init_env(init_env({ CARTESI_WATCHDOG_STATE_SOURCE = false }))
    end)
end)

test("config round-trips through config.json and keeps endpoints at run time", function()
    local cfg = config.from_init_env(init_env({ CARTESI_WATCHDOG_BLOCKCHAIN_ID = "31337" }))
    cfg.input_box_address = support.INPUT_BOX
    local document = json.decode(json.encode(config.persisted(cfg)))
    local loaded = config.load("/var/lib/watchdog", document, {
        CARTESI_WATCHDOG_SEQUENCER_URL = "http://rotated:3000",
    })
    eq(loaded.chain_id, 31337)
    eq(loaded.sequencer_url, "http://rotated:3000")
    eq(loaded.rpc_url, nil)
    eq(loaded.bootstrap_block, 0)
    eq(loaded.input_box_address, support.INPUT_BOX)
    eq(config.format_state_source(loaded.state_source), "range:state")
    assert(config.same_identity(document, config.persisted(cfg)))
    -- A v2 config.json may carry fields config.load does not read; they are ignored.
    document.long_block_range_error_codes = { "-32005" }
    config.load("/var/lib/watchdog", document, {})
    raises("operator", "not a version 2 watchdog config", function()
        document.version = 1
        config.load("/var/lib/watchdog", document, {})
    end)
end)

-- ── store ─────────────────────────────────────────────────────────────────

test("store finds the newest checkpoint as head and refuses stray entries", function()
    local store = support.state_dir(json, 5, 2)
    assert(require("lfs").mkdir(store:checkpoint_dir(12, 4)))
    local head = store:head()
    eq(head.block, 12)
    eq(head.input_count, 4)
    eq(#store:checkpoints(), 2)
    assert(require("lfs").mkdir(store:path("checkpoints", "junk")))
    raises("operator", "unexpected entry junk", function()
        store:head()
    end)
end)

test("store resets scratch space and writes JSON atomically", function()
    local store = support.state_dir(json, 0, 0)
    support.write(store:reset_work() .. "/leftover", "x")
    store:reset_work()
    eq(support.exists(store:path("work", "leftover")), false)
    store:write_json({ a = 1 }, "x.json")
    eq(store:read_json("x.json").a, 1)
    eq(support.exists(store:path("x.json.tmp")), false)
end)

-- ── incident ──────────────────────────────────────────────────────────────

test("store names the directory it cannot remove", function()
    local lfs = require("lfs")
    local dir = support.tmpdir() .. "/stuck"
    assert(lfs.mkdir(dir))
    local rmdir = lfs.rmdir
    lfs.rmdir = function()
        return nil, "Directory not empty"
    end
    local ok, err = pcall(store_mod.remove_tree, dir)
    lfs.rmdir = rmdir
    eq(ok, false)
    eq(select(1, errors.classify(err)), "internal")
    eq(select(2, errors.classify(err)), "cannot remove " .. dir .. ": Directory not empty")
end)

test("sequencer keeps the first 200 bytes of an error body", function()
    local http = {
        get = function()
            return { status = 500, body = string.rep("x", 1000) }
        end,
    }
    local ok, err = pcall(function()
        return require("watchdog.sequencer").new(http, json, "http://sequencer"):inclusion_block()
    end)
    eq(ok, false)
    eq(select(1, errors.classify(err)), "transient")
    eq(select(2, errors.classify(err)), "sequencer /finalized_state/inclusion_block: HTTP 500 " .. string.rep("x", 200))
end)

test("store removes its temporary file when a write fails", function()
    local dir = support.tmpdir()
    local open = io.open
    -- luacheck: push ignore 122 (a stub for io.open, restored below)
    io.open = function(path, mode)
        local file = assert(open(path, mode))
        return {
            write = function()
                return nil, "No space left on device"
            end,
            close = function()
                return file:close()
            end,
        }
    end
    local ok, err = pcall(store_mod.write_file_atomic, dir .. "/f", "data")
    io.open = open
    -- luacheck: pop
    eq(ok, false)
    assert(err:find("No space left on device", 1, true), err)
    eq(support.exists(dir .. "/f.tmp"), false)
    eq(support.exists(dir .. "/f"), false)
end)

test("incident compares canonical bytes with a file by offset and page", function()
    local dir = support.tmpdir()
    local a = string.rep("\0", 10000)
    local b = a:sub(1, 5000) .. "x" .. a:sub(5002, 9000) .. "y" .. a:sub(9002)
    support.write(dir .. "/b", b)
    local result = incident.compare(a, dir .. "/b")
    eq(result.first_difference, 5000)
    eq(result.differing_pages, 2)
    support.write(dir .. "/c", a)
    eq(incident.compare(a, dir .. "/c").identical, true)
    support.write(dir .. "/short", a:sub(1, 100))
    eq(incident.compare(a, dir .. "/short").first_difference, 100)
    eq(incident.compare(a:sub(1, 100), dir .. "/c").first_difference, 100)
end)

test("incident clear archives only the named block's incident", function()
    local store = support.state_dir(json, 0, 0)
    incident.latch(store, { kind = "state_mismatch", target_block = 7 }, now())
    raises("operator", "is for block 7, not 8", function()
        incident.clear(store, 8, "wrong block", now())
    end)
    local archive = incident.clear(store, 7, "drill", now())
    eq(incident.marker(store), nil)
    eq(json.decode(support.read(archive .. "/resolution.json")).reason, "drill")
    raises("operator", "no divergence is latched", function()
        incident.clear(store, 7, "again", now())
    end)
end)

test("incident latches on the directory alone and lets clear archive it", function()
    local store = support.state_dir(json, 0, 0)
    store:mkdir("incident")
    eq(incident.marker(store).kind, "unreadable_marker")
    support.write(store:path("incident", "divergence.json"), "")
    eq(incident.marker(store).kind, "unreadable_marker")
    incident.clear(store, 42, "torn marker", now())
    eq(incident.marker(store), nil)
end)

test("incident marks a collection still running as interrupted", function()
    local store = support.state_dir(json, 0, 0)
    incident.latch(store, { kind = "state_mismatch", target_block = 1 }, now())
    eq(incident.mark_interrupted(store), false)
    store:write_json({ collection = "running", sequencer_bytes = "incident/sequencer.bin" }, "incident",
        "evidence.json")
    eq(incident.mark_interrupted(store), true)
    eq(incident.evidence(store).collection, "interrupted")
    eq(incident.evidence(store).sequencer_bytes, "incident/sequencer.bin")
    eq(incident.mark_interrupted(store), false)
end)

test("incident collects the sequencer's bytes before anything local", function()
    local store = support.state_dir(json, 0, 0)
    local event = { kind = "state_mismatch", target_block = 7 }
    incident.latch(store, event, now())
    local working = support.tmpdir()
    local sequencer = support.fake_sequencer({ block = 7, bytes = "aX" })
    local download = sequencer.download_state
    sequencer.download_state = function(self, path)
        eq(support.exists(store:path("incident", "canonical")), false)
        eq(support.exists(store:path("incident", "canonical.bin")), false)
        eq(incident.evidence(store).collection, "running")
        return download(self, path)
    end
    local index = incident.collect(store, event, {
        sequencer = sequencer,
        canonical_bytes = "ab",
        machine = working,
        publish = function(from, to)
            assert(os.rename(from, to))
        end,
    })
    eq(index.collection, "finished")
    eq(index.sequencer_bytes, "incident/sequencer.bin")
    eq(index.comparison.first_difference, 1)
    eq(index.canonical_machine, "incident/canonical")
    eq(index.canonical_bytes, "incident/canonical.bin")
    eq(support.read(store:path("incident", "canonical.bin")), "ab")
    eq(incident.evidence(store).collection, "finished")
end)

test("incident records a failed item with its reason and keeps collecting", function()
    local store = support.state_dir(json, 0, 0)
    local event = { kind = "state_mismatch", target_block = 7 }
    incident.latch(store, event, now())
    -- A directory where canonical.bin's temporary file goes makes its write fail.
    store:mkdir("incident", "canonical.bin.tmp")
    local index = incident.collect(store, event, {
        sequencer = {
            download_state = function(_, path)
                support.write(path, "partial")
                errors.transient("GET /finalized_state: connection refused")
            end,
        },
        canonical_bytes = "ab",
        machine = support.tmpdir(),
        publish = function()
            error("No space left on device", 0)
        end,
    })
    eq(index.collection, "finished")
    eq(index.sequencer_bytes_missing, "transient: GET /finalized_state: connection refused")
    eq(index.comparison, nil)
    eq(index.comparison_missing, nil)
    eq(index.canonical_machine_missing, "internal: No space left on device")
    assert(index.canonical_bytes_missing:find("canonical.bin.tmp", 1, true))
    eq(support.exists(store:path("incident", "sequencer.bin.tmp")), false)
    eq(incident.marker(store).target_block, 7)
end)

-- ── machine ───────────────────────────────────────────────────────────────

--- A fake `cartesi` module whose machines read their registers, the pending
--- yield's header included, from `regs`, for the facade's status checks. Like
--- the emulator, `receive_cmio_request` reads a yield whatever length it
--- declares.
local function fake_cartesi(regs)
    local cartesi = {
        SHARING_ALL = 2,
        SHARING_NONE = 0,
        HTIF_DEV_HALT = 0,
        HTIF_DEV_CONSOLE = 1,
        HTIF_DEV_YIELD = 2,
        HTIF_YIELD_CMD_AUTOMATIC = 0,
        HTIF_YIELD_CMD_MANUAL = 1,
        HTIF_YIELD_MANUAL_REASON_RX_ACCEPTED = 1,
        HTIF_YIELD_MANUAL_REASON_RX_REJECTED = 2,
        HTIF_YIELD_MANUAL_REASON_TX_EXCEPTION = 4,
        HTIF_YIELD_AUTOMATIC_REASON_TX_REPORT = 4,
        HTIF_YIELD_REASON_INSPECT_STATE = 1,
    }
    function cartesi.new()
        return {
            load = function() end,
            destroy = function() end,
            read_reg = function(_, name)
                return assert(regs[name], name)
            end,
            receive_cmio_request = function()
                return regs.htif_tohost_cmd, regs.htif_tohost_reason, "payload"
            end,
            get_initial_config = function()
                return { nvram = { { label = "state", start = 0x1000, length = 0x1000 } } }
            end,
            send_cmio_response = function() end,
        }
    end
    return cartesi
end

test("machine ranks a halt or manual yield on the budget's last cycle above overflow", function()
    local regs = { mcycle = 7, imcyclemax = 7, iflags_H = 0, iflags_Y = 1,
        htif_tohost_dev = 2, htif_tohost_cmd = 1, htif_tohost_reason = 1, htif_tohost_data = 2 }
    local m = machine_mod.new(fake_cartesi(regs))
    local range = { kind = "range", label = "state" }
    m.check_source("/img", range)
    regs.iflags_Y = 0
    raises("operator", "is at mcycle_overflow", function()
        m.check_source("/img", range)
    end)
    regs.iflags_H, regs.htif_tohost_dev = 1, 0
    raises("operator", "is at halt with exit code 1", function()
        m.check_source("/img", range)
    end)
end)

test("machine ranks a pending input yield above a halt, as the step does", function()
    -- Only a preset image sets both flags.
    local regs = { mcycle = 0, imcyclemax = 7, iflags_H = 1, iflags_Y = 1,
        htif_tohost_dev = 2, htif_tohost_cmd = 1, htif_tohost_reason = 1, htif_tohost_data = 2 }
    local m = machine_mod.new(fake_cartesi(regs))
    local range = { kind = "range", label = "state" }
    m.check_source("/img", range)
    regs.htif_tohost_reason = 2
    raises("operator", "is at rejected", function()
        m.check_source("/img", range)
    end)
    -- Once delivery clears iflags.Y, tohost still holds the yield header,
    -- which carries no exit code.
    regs.iflags_Y = 0
    raises("operator", "is at halt, not waiting", function()
        m.check_source("/img", range)
    end)
end)

test("machine fails loud when the machine does not take a cmio response", function()
    -- The fake's send leaves iflags.Y set, as the emulator's no-op does.
    local m = machine_mod.new(fake_cartesi({ mcycle = 0, imcyclemax = 7, iflags_H = 0, iflags_Y = 1,
        htif_tohost_dev = 2, htif_tohost_cmd = 1, htif_tohost_reason = 1, htif_tohost_data = 0 }))
    raises("internal", "did not take", function()
        m.check_source("/img", { kind = "inspect" })
    end)
end)

test("machine classifies a pending yield from the HTIF header, never its declared length", function()
    -- Every header declares one byte past the TX buffer.
    local regs = { mcycle = 0, imcyclemax = 7, iflags_H = 0, iflags_Y = 1, htif_tohost_data = (1 << 21) + 1 }
    local cartesi = fake_cartesi(regs)
    local m = machine_mod.new(cartesi)
    local YIELD, MANUAL = cartesi.HTIF_DEV_YIELD, cartesi.HTIF_YIELD_CMD_MANUAL
    local RX_ACCEPTED = cartesi.HTIF_YIELD_MANUAL_REASON_RX_ACCEPTED
    local function check(dev, cmd, reason)
        regs.htif_tohost_dev, regs.htif_tohost_cmd, regs.htif_tohost_reason = dev, cmd, reason
        m.check_source("/img", { kind = "range", label = "state" })
    end
    check(YIELD, MANUAL, RX_ACCEPTED)
    raises("operator", "is at rejected", function()
        check(YIELD, MANUAL, cartesi.HTIF_YIELD_MANUAL_REASON_RX_REJECTED)
    end)
    raises("operator", 'is at exception "payload"', function()
        check(YIELD, MANUAL, cartesi.HTIF_YIELD_MANUAL_REASON_TX_EXCEPTION)
    end)
    -- Only a preset template carries iflags.Y under another command or device.
    raises("operator", "is at unexpected yield (dev 2, cmd 0, reason 1)", function()
        check(YIELD, cartesi.HTIF_YIELD_CMD_AUTOMATIC, RX_ACCEPTED)
    end)
    raises("operator", "is at unexpected yield (dev 1, cmd 1, reason 1)", function()
        check(cartesi.HTIF_DEV_CONSOLE, MANUAL, RX_ACCEPTED)
    end)
end)

-- ── tick ──────────────────────────────────────────────────────────────────

local function tick_with(store, inputs, sequencer_state, script, rpc_opts, bootstrap_block)
    local reader = l1_reader(inputs, rpc_opts)
    return tick.run({
        chain_id = support.CHAIN_ID,
        state_source = { kind = "range", label = "state" },
        bootstrap_block = bootstrap_block or 0,
    }, {
        store = store,
        machine = support.fake_machine(script),
        sequencer = support.fake_sequencer(sequencer_state),
        l1 = reader,
        now = now,
    })
end

--- Collect a diverged tick's evidence, as `main` does after signalling.
local function collect_evidence(store, outcome)
    return incident.collect(store, outcome.incident, outcome.evidence)
end

-- The fake machine appends each accepted payload's last byte to its state.
local function payloads(...)
    local inputs = {}
    for i, payload in ipairs({ ... }) do
        inputs[i] = { block = i + 10, payload = payload }
    end
    return inputs
end

test("tick is idle while the sequencer stays at the head", function()
    local store = support.state_dir(json, 11, 1, "a")
    eq(tick_with(store, payloads("a"), { block = 11 }).kind, "idle")
end)

test("tick replays to the digest's block and advances the head on agreement", function()
    local store = support.state_dir(json, 11, 1, "a")
    local outcome = tick_with(store, payloads("a", "b", "c"), { polled = 12, block = 13, sha256 = "abc" })
    eq(outcome.kind, "agreed")
    eq(outcome.head.block, 13)
    eq(outcome.head.input_count, 3)
    eq(#store:checkpoints(), 1)
    eq(store:head().block, 13)
    eq(support.read(store:head().dir .. "/state"), "abc")
end)

test("tick latches a state mismatch with evidence and keeps the head", function()
    local store = support.state_dir(json, 11, 1, "a")
    local outcome = tick_with(store, payloads("a", "b"), { block = 12, sha256 = "aX", bytes = "aX" })
    eq(outcome.kind, "diverged")
    local marker = incident.marker(store)
    eq(marker.kind, "state_mismatch")
    eq(marker.target_block, 12)
    eq(marker.agreed.block, 11)
    eq(marker.canonical_sha256, "ab")
    -- The latch is written before any evidence.
    eq(incident.evidence(store), nil)
    eq(support.exists(store:path("incident", "canonical")), false)
    eq(collect_evidence(store, outcome).comparison.first_difference, 1)
    eq(support.read(store:path("incident", "canonical", "state")), "ab")
    eq(store:head().block, 11)
    eq(tick_with(store, payloads("a", "b"), { block = 12, sha256 = "ab" }).kind, "latched")
end)

test("tick records evidence as missing when the sequencer moved on", function()
    local store = support.state_dir(json, 11, 1, "a")
    collect_evidence(store, tick_with(store, payloads("a", "b"), { block = 12, sha256 = "zz", served_block = 13 }))
    eq(incident.evidence(store).sequencer_bytes_missing, "transient: the sequencer moved on to block 13")
    eq(support.exists(store:path("incident", "sequencer.bin.tmp")), false)
    eq(support.exists(store:path("incident", "sequencer.bin")), false)
end)

test("tick latches a dead canonical machine at the input that stopped it", function()
    local store = support.state_dir(json, 11, 1, "a")
    local outcome = tick_with(store, payloads("a", "b", "c"), { block = 13, sha256 = "abc" }, {
        statuses = { { kind = "halted", exit_code = 7 } },
    })
    eq(outcome.kind, "diverged")
    eq(outcome.evidence.machine ~= nil, true)
    eq(outcome.evidence.canonical_bytes, nil)
    local marker = incident.marker(store)
    eq(marker.kind, "canonical_machine_dead")
    eq(marker.stop.status, "halted")
    eq(marker.stop.input_index, 1)
    eq(marker.stop.input_block, 12)
end)

test("tick latches a dead canonical machine whose close fails, without its machine as evidence", function()
    local store = support.state_dir(json, 11, 1, "a")
    local outcome = tick_with(store, payloads("a", "b", "c"), { block = 13, sha256 = "abc" }, {
        statuses = { { kind = "halted", exit_code = 7 } },
        close_error = "close failed",
    })
    eq(outcome.kind, "diverged")
    eq(incident.marker(store).kind, "canonical_machine_dead")
    eq(incident.marker(store).stop.input_index, 1)
    local index = incident.collect(store, outcome.incident, outcome.evidence)
    eq(index.canonical_machine, nil)
    eq(index.canonical_machine_missing, "internal: close failed")
    eq(support.exists(store:path("incident", "canonical")), false)
    eq(store:head().block, 11)
end)

test("tick fails without publishing when closing an advanced machine fails", function()
    local store = support.state_dir(json, 11, 1, "a")
    raises("internal", "close failed", function()
        tick_with(store, payloads("a", "b", "c"), { block = 13, sha256 = "abc" }, { close_error = "close failed" })
    end)
    eq(incident.marker(store), nil)
    eq(store:head().block, 11)
end)

test("tick continues past a rejected input", function()
    local store = support.state_dir(json, 11, 1, "a")
    local outcome = tick_with(store, payloads("a", "b", "c"), { block = 13, sha256 = "ac" }, {
        statuses = { { kind = "rejected" } },
    })
    eq(outcome.kind, "agreed")
end)

test("tick latches a regression below an agreed block", function()
    local store = support.state_dir(json, 11, 1, "a")
    local outcome = tick_with(store, payloads("a"), { block = 10 })
    eq(outcome.kind, "diverged")
    eq(outcome.evidence, nil)
    eq(incident.marker(store).kind, "inclusion_block_regressed")
end)

test("tick reports a divergence it cannot latch", function()
    local store = support.state_dir(json, 11, 1, "a")
    local mkdir = store.mkdir
    store.mkdir = function(self, name, ...)
        if name == "incident" then
            errors.operator("cannot create incident: Read-only file system")
        end
        return mkdir(self, name, ...)
    end
    local outcome = tick_with(store, payloads("a"), { block = 10 })
    eq(outcome.kind, "diverged")
    eq(outcome.latch_error, "cannot create incident: Read-only file system")
    eq(outcome.incident.kind, "inclusion_block_regressed")
    eq(incident.marker(store), nil)
end)

test("tick keeps the latch and its evidence when only the latch record cannot be written", function()
    local store = support.state_dir(json, 11, 1, "a")
    local write_json = store.write_json
    store.write_json = function(self, value, ...)
        if select(-1, ...) == "divergence.json" then
            error("No space left on device", 0)
        end
        return write_json(self, value, ...)
    end
    local outcome = tick_with(store, payloads("a", "b"), { block = 12, sha256 = "aX", bytes = "aX" })
    eq(outcome.kind, "diverged")
    eq(outcome.latch_error, nil)
    eq(outcome.record_error, "No space left on device")
    eq(incident.marker(store).kind, "unreadable_marker")
    eq(collect_evidence(store, outcome).canonical_machine, "incident/canonical")
end)

test("tick idles while the sequencer has not reached the bootstrap block", function()
    local store = support.state_dir(json, 11, 1, "a")
    local outcome = tick_with(store, payloads("a"), { block = 0 }, nil, nil, 11)
    eq(outcome.kind, "idle")
    eq(outcome.sequencer_block, 0)
    eq(incident.marker(store), nil)
end)

test("tick finishes an interrupted prune of an older checkpoint", function()
    local store = support.state_dir(json, 11, 1, "a")
    local stale = store:checkpoint_dir(5, 0)
    assert(require("lfs").mkdir(stale))
    support.write(stale .. "/leftover", "half removed")
    eq(tick_with(store, payloads("a", "b"), { block = 12, sha256 = "ab" }).kind, "agreed")
    eq(#store:checkpoints(), 1)
    eq(support.exists(stale), false)
end)

test("tick refuses an RPC for another chain and a missing head", function()
    local store = support.state_dir(json, 11, 1, "a")
    raises("operator", "does not serve chain 31337", function()
        tick_with(store, payloads("a", "b"), { block = 12, sha256 = "ab" }, nil, { chain_id = 1 })
    end)
    store:remove("checkpoints")
    raises("operator", "run init", function()
        tick_with(store, payloads("a"), { block = 12 })
    end)
end)

-- ── bootstrap ─────────────────────────────────────────────────────────────

local function bootstrap_with(store, env, inputs, script, rpc_opts)
    local cfg = config.from_init_env(init_env(env))
    cfg.state_dir = store.dir
    local image = support.tmpdir()
    support.write(image .. "/state", "genesis")
    cfg.bootstrap_dir = image
    return bootstrap.run(cfg, {
        store = store,
        machine = support.fake_machine(script),
        l1 = l1_reader(inputs or {}, rpc_opts),
    })
end

test("bootstrap stores the bootstrap machine and persists the config", function()
    local store = store_mod.open(support.tmpdir(), json)
    local result = bootstrap_with(store, { CARTESI_WATCHDOG_CM_SNAPSHOT_SAFE_BLOCK = "5" }, { { block = 3 } })
    eq(result.kind, "initialized")
    eq(store:head().block, 5)
    eq(store:head().input_count, 1)
    eq(store:read_json("config.json").chain_id, support.CHAIN_ID)
    eq(bootstrap_with(store, { CARTESI_WATCHDOG_CM_SNAPSHOT_SAFE_BLOCK = "5" }, { { block = 3 } }).kind,
        "already_initialized")
end)

test("bootstrap refuses a different deployment on an initialized directory", function()
    local store = store_mod.open(support.tmpdir(), json)
    bootstrap_with(store, {})
    raises("operator", "initialized for another deployment or state source", function()
        bootstrap_with(store, { CARTESI_WATCHDOG_STATE_SOURCE = "inspect" })
    end)
end)

test("bootstrap requires the template when no input precedes the block", function()
    local store = store_mod.open(support.tmpdir(), json)
    raises("operator", "differs from the on-chain template hash", function()
        bootstrap_with(store, {}, {}, { root_hash = string.rep("\1", 32) })
    end)
    eq(store:exists("config.json"), false)
end)

test("bootstrap refuses a machine whose contents do not hash to its stored root", function()
    local store = store_mod.open(support.tmpdir(), json)
    raises("operator", "hash-tree verification", function()
        bootstrap_with(store, {}, { { block = 3 } }, { corrupt_tree = true })
    end)
    eq(store:exists("config.json"), false)
    eq(#store:checkpoints(), 0)
end)

test("bootstrap refuses a machine the tick cannot run in place", function()
    local store = store_mod.open(support.tmpdir(), json)
    raises("operator", "Permission denied; make its files writable (chmod -R u+w ", function()
        bootstrap_with(store, {}, {}, { open_error = "cannot load stored machine: Permission denied" })
    end)
    eq(store:exists("config.json"), false)
    eq(#store:checkpoints(), 0)
end)

test("bootstrap validates an existing config like tick would", function()
    local store = store_mod.open(support.tmpdir(), json)
    bootstrap_with(store, {})
    local document = store:read_json("config.json")
    document.bootstrap_block = -1
    store:write_json(document, "config.json")
    raises("operator", "config.json bootstrap_block must be a non-negative integer", function()
        bootstrap_with(store, {})
    end)
end)

test("bootstrap refuses to delete an agreed head beside a missing config", function()
    local store = support.state_dir(json, 9, 2, "agreed")
    raises("operator", "but no config.json", function()
        bootstrap_with(store, { CARTESI_WATCHDOG_CM_SNAPSHOT_SAFE_BLOCK = "5" })
    end)
    eq(store:head().block, 9)
end)

test("bootstrap refuses a snapshot inside the directory it replaces", function()
    local store = store_mod.open(support.tmpdir(), json)
    local cfg = config.from_init_env(init_env({}))
    cfg.state_dir = store.dir
    cfg.bootstrap_dir = store:path("checkpoints", "copied")
    raises("operator", "which init replaces", function()
        bootstrap.run(cfg, { store = store, machine = support.fake_machine(), l1 = l1_reader({}) })
    end)
end)

test("bootstrap restarts an interrupted init", function()
    local store = support.state_dir(json, 5, 0, "partial")
    local result = bootstrap_with(store, { CARTESI_WATCHDOG_CM_SNAPSHOT_SAFE_BLOCK = "5" }, { { block = 3 } })
    eq(result.kind, "initialized")
    eq(store:head().input_count, 1)
end)

test("bootstrap refuses a pinned chain id the RPC does not serve", function()
    local store = store_mod.open(support.tmpdir(), json)
    raises("operator", "CARTESI_WATCHDOG_BLOCKCHAIN_ID is 5", function()
        bootstrap_with(store, { CARTESI_WATCHDOG_BLOCKCHAIN_ID = "5" })
    end)
end)

-- ── metrics ───────────────────────────────────────────────────────────────

test("metrics match the golden status files", function()
    local report = {
        chain_id = 11155111,
        app_address = "0x4ce633ca2f0dd4b4ce6d2a1bcf0b8bd0db0f0ba0",
        timestamp = 1790000000,
        head_block = 123,
    }
    report.exit_code = 0
    eq(metrics.render(report), support.read("sequencer/watchdog/tests/fixtures/watchdog_status_ok.prom"))
    report.exit_code, report.divergence_kind = 2, "state_mismatch"
    eq(metrics.render(report), support.read("sequencer/watchdog/tests/fixtures/watchdog_status_failed.prom"))
end)

test("metrics label an unknown deployment when the config is unreadable", function()
    local text = metrics.render({ exit_code = 1, timestamp = 1 })
    assert(text:find('cartesi_watchdog_status{app_address="unknown",chain="unknown",state="warning"} 1', 1, true))
end)

-- ── main ──────────────────────────────────────────────────────────────────

--- A stdout stand-in collecting what a command prints.
local function sink()
    local chunks = {}
    return {
        write = function(_, ...)
            for _, chunk in ipairs({ ... }) do
                chunks[#chunks + 1] = chunk
            end
        end,
        text = function()
            return table.concat(chunks)
        end,
    }
end

local function main_factory(inputs, sequencer_state, script)
    return {
        machine = function()
            return support.fake_machine(script)
        end,
        l1 = function()
            return (l1_reader(inputs))
        end,
        sequencer = function()
            return support.fake_sequencer(sequencer_state)
        end,
    }
end

test("main tick exits 0/2 and records last_tick.json and status.prom", function()
    local main = require("watchdog.main")
    local store = support.state_dir(json, 11, 1, "a")
    local cfg = config.from_init_env(init_env({ CARTESI_WATCHDOG_BLOCKCHAIN_ID = "31337" }))
    cfg.input_box_address = support.INPUT_BOX
    store:write_json(config.persisted(cfg), "config.json")
    local env = { CARTESI_WATCHDOG_STATE_DIR = store.dir }

    local function run(argv, factory, stdout)
        return main.run(argv, { env = env, factory = factory, stdout = stdout })
    end
    eq(run({ "tick" }, main_factory(payloads("a", "b"), { block = 12, sha256 = "ab" })), 0)
    eq(store:read_json("last_tick.json").outcome, "agreed")
    assert(support.read(store:path("status.prom")):find('state="ok"} 1', 1, true))

    eq(run({ "tick" }, main_factory(payloads("a", "b", "c"), { block = 13, sha256 = "abX" })), 2)
    assert(support.read(store:path("status.prom")):find('kind="state_mismatch"} 1', 1, true))
    eq(run({ "tick" }, main_factory({}, {})), 2)
    eq(store:read_json("last_tick.json").outcome, "latched")

    local out = sink()
    eq(run({ "status" }, nil, out), 0)
    local status = json.decode(out:text())
    eq(status.latched, true)
    eq(status.head.block, 12)
    eq(status.divergence.target_block, 13)
    eq(status.divergence.evidence.collection, "finished")
    eq(status.divergence.evidence.canonical_machine, "incident/canonical")

    eq(run({ "clear", "--block", "12", "--reason", "drill" }), 1)
    eq(run({ "clear", "--block=13", "--reason=drill" }, nil, sink()), 0)
    eq(incident.marker(store), nil)

    local missing = store.dir .. "-mistyped"
    eq(main.run({ "clear", "--block=13", "--reason=drill" },
        { env = { CARTESI_WATCHDOG_STATE_DIR = missing }, stdout = sink() }), 1)
    eq(require("lfs").attributes(missing, "mode"), nil)
end)

test("main tick keeps exit 2 while latched even when nothing else can run", function()
    local main = require("watchdog.main")
    local store = support.state_dir(json, 11, 1, "a")
    incident.latch(store, { kind = "state_mismatch", target_block = 12 }, now())
    store:write_json({ collection = "running" }, "incident", "evidence.json")
    eq(main.run({ "tick" }, { env = { CARTESI_WATCHDOG_STATE_DIR = store.dir }, factory = main_factory({}, {}) }), 2)
    eq(incident.evidence(store).collection, "interrupted")
    assert(support.read(store:path("status.prom")):find('kind="state_mismatch"} 1', 1, true))
end)

--- A state directory initialized for `main` with its head at block 11.
local function main_state_dir()
    local store = support.state_dir(json, 11, 1, "a")
    local cfg = config.from_init_env(init_env({ CARTESI_WATCHDOG_BLOCKCHAIN_ID = "31337" }))
    cfg.input_box_address = support.INPUT_BOX
    store:write_json(config.persisted(cfg), "config.json")
    return store, { CARTESI_WATCHDOG_STATE_DIR = store.dir }
end

test("main tick keeps a divergence latched when its evidence cannot be kept", function()
    local main = require("watchdog.main")
    local store, env = main_state_dir()
    local disk_full = { publish_error = "No space left on device" }

    eq(main.run({ "tick" }, { env = env, factory = main_factory(payloads("a", "b"),
        { block = 12, sha256 = "aX", bytes = "aX" }, disk_full) }), 2)
    eq(incident.marker(store).kind, "state_mismatch")
    assert(support.read(store:path("status.prom")):find('state="failed"} 1', 1, true))
    local evidence = incident.evidence(store)
    eq(evidence.collection, "finished")
    eq(evidence.canonical_machine_missing, "internal: No space left on device")
    eq(evidence.sequencer_bytes, "incident/sequencer.bin")
    eq(evidence.canonical_bytes, "incident/canonical.bin")
    -- An agreeing sequencer later does not clear the latch; only `clear` does.
    eq(main.run({ "tick" }, { env = env, factory = main_factory(payloads("a", "b", "c"),
        { block = 13, sha256 = "abc" }) }), 2)
    eq(store:head().block, 11)
end)

test("main tick signals a divergence before collecting its evidence", function()
    local main = require("watchdog.main")
    local store, env = main_state_dir()
    local factory = main_factory(payloads("a", "b"), { block = 12, sha256 = "aX", bytes = "aX" })
    local signalled
    factory.sequencer = function()
        local sequencer = support.fake_sequencer({ block = 12, sha256 = "aX", bytes = "aX" })
        local download = sequencer.download_state
        sequencer.download_state = function(self, path)
            signalled = store:read_json("last_tick.json").outcome == "diverged"
                and support.read(store:path("status.prom")):find('state="failed"} 1', 1, true) ~= nil
            return download(self, path)
        end
        return sequencer
    end
    eq(main.run({ "tick" }, { env = env, factory = factory }), 2)
    eq(signalled, true)
    eq(incident.evidence(store).comparison.first_difference, 1)
end)

test("main tick exits 2 for a divergence it cannot latch", function()
    local main = require("watchdog.main")
    local store, env = main_state_dir()
    local latch = incident.latch
    incident.latch = function()
        errors.operator("cannot create incident: No space left on device")
    end
    local code = main.run({ "tick" }, { env = env, factory = main_factory(payloads("a", "b"),
        { block = 12, sha256 = "aX", bytes = "aX" }) })
    incident.latch = latch
    eq(code, 2)
    eq(store:read_json("last_tick.json").message,
        "divergence not latched: cannot create incident: No space left on device")
    assert(support.read(store:path("status.prom")):find('state="failed"} 1', 1, true))
    eq(support.exists(store:path("incident")), false)
end)

test("main tick writes the state directory's status.prom when the metrics path is relative", function()
    local main = require("watchdog.main")
    local store, env = main_state_dir()
    env.CARTESI_WATCHDOG_METRICS_FILE = "status.prom"
    eq(main.run({ "tick" }, { env = env, factory = main_factory(payloads("a"), { block = 11 }) }), 0)
    assert(support.read(store:path("status.prom")):find('state="ok"} 1', 1, true))
end)

test("main tick without a state directory exits 1 and still reports", function()
    local main = require("watchdog.main")
    local metrics_file = support.tmpdir() .. "/status.prom"
    eq(main.run({ "tick" }, { env = { CARTESI_WATCHDOG_METRICS_FILE = metrics_file }, factory = main_factory({}, {}) }),
        1)
    assert(support.read(metrics_file):find('state="warning"} 1', 1, true))
end)

test("errors classify raised failures", function()
    local _, err = pcall(errors.transient, "rpc %d", 5)
    eq(select(1, errors.classify(err)), "transient")
    eq(select(2, errors.classify(err)), "rpc 5")
    _, err = pcall(error, "boom")
    eq(select(1, errors.classify(err)), "internal")
end)

os.exit(runner.run(arg[1]) and 0 or 1)
