require 'json'

file_path = 'jortt_swagger_doc_v3.json'
output_file_path = 'jortt_swagger_doc_v3_fixed.json'

swagger_data = JSON.parse(File.read(file_path))

operation_id_occurrences = Hash.new { |hash, key| hash[key] = [] }

# First pass: collect all operationIds and their locations
swagger_data['paths'].each do |path, methods|
  methods.each do |method, details|
    if details.is_a?(Hash) && details.key?('operationId')
      op_id = details['operationId']
      operation_id_occurrences[op_id] << { path: path, method: method }
    end
  end
end

replacements = []
# Keep track of newly generated IDs to ensure they don't conflict with each other within this run
generated_new_op_ids = {}

operation_id_occurrences.each do |op_id, locations|
  if locations.length > 1
    # Duplicate operationId found
    locations.each_with_index do |location, i|
      path = location[:path]
      method = location[:method]

      # Sanitize path to be part of operationId
      sanitized_path = path.gsub(/[^a-zA-Z0-9_]/, '_').gsub(/__+/, '_').gsub(/^_|_$/, '')

      version_suffix = ''
      if path.start_with?('/v2/')
        version_suffix = '_v2'
      elsif path.start_with?('/v1/')
        version_suffix = '_v1'
      end

      # Base for the new operationId
      new_op_id_base = "#{op_id.gsub(/[^a-zA-Z0-9_]/, '_').gsub(/__+/, '_').gsub(/^_|_$/, '')}#{version_suffix}"
      # Append a descriptive suffix
      # new_op_id = "#{new_op_id_base}_#{sanitized_path}_#{method}".downcase
      new_op_id = new_op_id_base.downcase # use shorter form

      # Ensure uniqueness by adding a counter if needed, checking against existing op_ids AND generated_new_op_ids
      counter = 1
      original_new_op_id = new_op_id
      while operation_id_occurrences.keys.include?(new_op_id) || generated_new_op_ids.key?(new_op_id)
        new_op_id = "#{original_new_op_id}_#{counter}"
        counter += 1
      end

      puts "Duplicate found: '#{op_id}' at path '#{path}' method '#{method}'. Changing to '#{new_op_id}'"

      replacements << {
        path: path,
        method: method,
        old_op_id: op_id,
        new_op_id: new_op_id
      }

      generated_new_op_ids[new_op_id] = true # Mark this new ID as generated
    end
  end
end

# Apply replacements to the swagger_data
replacements.each do |r|
  path = r[:path]
  method = r[:method]
  new_op_id = r[:new_op_id]
  swagger_data['paths'][path][method]['operationId'] = new_op_id
end

# Write the modified JSON back to the file
File.write(output_file_path, JSON.pretty_generate(swagger_data))
