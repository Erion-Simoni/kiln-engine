#!/usr/bin/env python3
"""Run the shared export acceptance catalog serially, stopping on first failure."""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

REPO = Path(__file__).resolve().parents[2]
CATALOG = Path(__file__).with_name('scenarios.json')
BACKENDS = ('native', 'browser')
ENV_KEYS = {
    'KILN_PIXEL_SCENARIO', 'KILN_PIXEL_EXPECT_GREEN_BOUNDS',
    'KILN_PIXEL_REQUIRE_BLUE_READY', 'KILN_PIXEL_REQUIRE_MOTION',
    'KILN_PIXEL_REQUIRE_BLEND', 'KILN_PIXEL_TEST_ANIMATION_STATES',
    'KILN_PIXEL_TEST_POINTER', 'KILN_PIXEL_EXPECT_AUDIO_STARTS',
    'KILN_EXPECT_SPRITE_DROPS',
}


def relative_path(value, root=REPO, generated=False):
    """Reject traversal, absolute paths and links escaping the repository."""
    if not isinstance(value, str) or not value or '\\' in value or ':' in value:
        raise ValueError('Expected a repository-relative path')
    if any(part in ('', '.', '..') for part in value.split('/')):
        raise ValueError('Path traversal is not allowed')
    path = Path(value)
    if path.is_absolute() or (generated and path.parts[0] != 'target'):
        raise ValueError('Generated projects/evidence must be under target/')
    if generated:
        current = root
        for part in path.parts:
            current = current / part
            if current.is_symlink():
                raise ValueError('Generated paths cannot contain symbolic links')
    resolved = (root / path).resolve()
    if not resolved.is_relative_to(root.resolve()):
        raise ValueError('Path leaves repository')
    return path


def validate_env(values):
    if not isinstance(values, dict) or set(values) - ENV_KEYS:
        raise ValueError('Unknown scenario environment key')
    for key, value in values.items():
        if not isinstance(value, str) or not value or '\n' in value or '\r' in value:
            raise ValueError('Scenario values must be nonempty single-line strings')
        if key == 'KILN_PIXEL_EXPECT_GREEN_BOUNDS':
            if not re.fullmatch(r'-?\d+,-?\d+,-?\d+,-?\d+', value):
                raise ValueError('Bounds need four comma-separated integers')
        elif key == 'KILN_PIXEL_EXPECT_AUDIO_STARTS':
            if not value.isdecimal():
                raise ValueError('Audio count must be a nonnegative integer')
        elif key != 'KILN_PIXEL_SCENARIO' and value not in ('0', '1'):
            raise ValueError('Scenario flags must be 0 or 1')


def load_catalog(path=CATALOG, root=REPO):
    data = json.loads(path.read_text())
    if not isinstance(data, dict) or data.get('version') != 1 or not isinstance(data.get('cases'), list):
        raise ValueError('Expected version 1 scenario catalog')
    if not 1 <= len(data['cases']) <= 128:
        raise ValueError('Catalog needs 1..128 cases')
    ids = set()
    for case in data['cases']:
        if not isinstance(case, dict):
            raise ValueError('Cases must be objects')
        if not isinstance(case.get('project'), str):
            raise ValueError('Project path must be a string')
        if set(case) - {'id', 'project', 'env', 'evidence', 'overrides', 'setup'}:
            raise ValueError('Unknown case field')
        name = case.get('id', '')
        if not isinstance(name, str) or not re.fullmatch(r'[a-z0-9_]+', name) or name in ids:
            raise ValueError('Case IDs must be unique lowercase identifiers')
        ids.add(name)
        validate_env(case.get('env', {}))
        if 'KILN_PIXEL_SCENARIO' not in case.get('env', {}):
            raise ValueError('Every case needs a named pixel scenario')
        if set(case.get('evidence', {})) != set(BACKENDS):
            raise ValueError('Every case needs native and browser evidence paths')
        overrides = case.get('overrides', {})
        if not isinstance(overrides, dict) or set(overrides) - set(BACKENDS):
            raise ValueError('Unknown backend override')
        for values in overrides.values():
            validate_env(values)
        setup = case.get('setup')
        if setup is not None:
            if not isinstance(setup, dict) or setup.get('kind') not in ('sprite_stress', 'camera_edge'):
                raise ValueError('Unknown setup action')
            allowed = {'kind', 'visible'} if setup['kind'] == 'sprite_stress' else {'kind'}
            if set(setup) - allowed or ('visible' in setup and not isinstance(setup['visible'], bool)):
                raise ValueError('Invalid setup configuration')
        for backend in BACKENDS:
            project = case['project'].replace('{backend}', backend)
            if '{' in project or '}' in project:
                raise ValueError('Unknown project placeholder')
            relative_path(project, root, generated=setup is not None)
            relative_path(case['evidence'][backend], root, generated=True)
            if setup is None and not (root / project / 'kiln.toml').is_file():
                raise ValueError(f'Missing project: {project}')
    return data['cases']


def build_plan(case, backend, runtime='target/debug/web-runtime', evidence_root=None, root=REPO):
    project = case['project'].replace('{backend}', backend)
    env = {'KILN_ATLAS_PROJECT': project, **case['env'], **case.get('overrides', {}).get(backend, {})}
    evidence = case['evidence'][backend]
    if evidence_root is not None:
        relative_path(evidence_root, root, generated=True)
        evidence = f'{evidence_root}/{case["id"]}-{backend}'
    env['KILN_ATLAS_PLAYER_EVIDENCE' if backend == 'native' else 'WEB_ATLAS_EVIDENCE'] = evidence
    command = ([sys.executable, 'tests/native/atlas_player_smoke.py'] if backend == 'native'
               else ['node', 'tests/web/atlas.cjs', runtime])
    setup = case.get('setup')
    setup_command = None
    if setup and setup['kind'] == 'sprite_stress':
        setup_command = [sys.executable, 'tools/make_sprite_stress.py', project]
        if setup.get('visible'):
            setup_command.append('--visible')
    return {'id': case['id'], 'backend': backend, 'command': command, 'env': env,
            'setup': setup, 'setup_command': setup_command}


def isolated_environment(values, inherited=None):
    env = dict(os.environ if inherited is None else inherited)
    for key in list(env):
        if key.startswith('KILN_PIXEL_') or key in {
            'KILN_ATLAS_PROJECT', 'KILN_ATLAS_PLAYER_EVIDENCE',
            'WEB_ATLAS_EVIDENCE', 'KILN_EXPECT_SPRITE_DROPS', 'WEB_ATLAS_EXPORT',
        }:
            env.pop(key)
    env.update(values)
    return env


def run_setup(plan, root=REPO, execute=subprocess.run):
    if not plan['setup']:
        return 0
    if plan['setup_command']:
        return execute(plan['setup_command'], cwd=root, check=False).returncode
    destination = root / relative_path(plan['env']['KILN_ATLAS_PROJECT'], root, generated=True)
    # The fixed generated fixture is rebuilt from its source before each invocation.
    if destination.exists():
        if destination.is_symlink():
            raise ValueError('Generated fixture cannot be a symbolic link')
        shutil.rmtree(destination)
    shutil.copytree(root / 'samples/camera_dead_zone', destination)
    script = destination / 'scripts/main.ks'
    script.write_text(script.read_text().replace('180.0', '220.0'))
    return 0


def run_plans(plans, root=REPO, execute=subprocess.run, inherited=None):
    for plan in plans:
        print(f'::group::{plan["backend"]}: {plan["id"]}', flush=True)
        try:
            status = run_setup(plan, root, execute)
            if status == 0:
                status = execute(plan['command'], cwd=root, check=False,
                                 env=isolated_environment(plan['env'], inherited)).returncode
            if status:
                return status
        finally:
            print('::endgroup::', flush=True)
    return 0


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--backend', required=True, choices=BACKENDS)
    parser.add_argument('--case', action='append', dest='selected')
    parser.add_argument('--runtime', default='target/debug/web-runtime')
    parser.add_argument('--evidence-root')
    parser.add_argument('--catalog', type=Path, default=CATALOG)
    parser.add_argument('--dry-run', action='store_true')
    args = parser.parse_args(argv)
    try:
        cases = load_catalog(args.catalog)
        if args.selected:
            missing = set(args.selected) - {case['id'] for case in cases}
            if missing:
                raise ValueError(f'Unknown cases: {sorted(missing)}')
            cases = [case for case in cases if case['id'] in args.selected]
        plans = [build_plan(case, args.backend, args.runtime, args.evidence_root) for case in cases]
        if args.dry_run:
            print(json.dumps(plans, indent=2))
            return 0
        return run_plans(plans)
    except (OSError, ValueError, KeyError, TypeError) as error:
        parser.exit(2, f'Scenario runner: {error}\n')


if __name__ == '__main__':
    sys.exit(main())
