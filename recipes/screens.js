function recipe(board) {
  const screens = new Set(board.flows.flatMap(flow => flow.steps.map(step => step.item_id)))
  return board.items.filter(item => item.kind === "save" && screens.has(item.id)).map(item => ({
    id: item.id, title: item.title, hash: item.hash, tags: item.tags
  }))
}
