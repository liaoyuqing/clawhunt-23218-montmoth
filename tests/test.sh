#!/bin/bash
# Harbor verifier entry point for the MontMoth task.
#
# The script runs the black box verifier against the candidate workspace and
# writes the reward file that Harbor reads. The task package and the candidate
# workspace are separate trees, and the verifier refuses to run when they are
# not.
set -uo pipefail

TASK_ROOT="${TASK_ROOT:-/tests}"
CANDIDATE_ROOT="${CANDIDATE_ROOT:-/workspace}"
REWARD_DIR="${REWARD_DIR:-/logs/verifier}"
REPORT="${REWARD_DIR}/report.json"

mkdir -p "${REWARD_DIR}"

cd "${TASK_ROOT}"
python3 harness/verifier.py \
    --root "${TASK_ROOT}" \
    --candidate "${CANDIDATE_ROOT}" \
    --json "${REPORT}"
STATUS=$?

if [ "${STATUS}" -eq 0 ]; then
    echo 1 > "${REWARD_DIR}/reward.txt"
else
    echo 0 > "${REWARD_DIR}/reward.txt"
fi

exit "${STATUS}"
