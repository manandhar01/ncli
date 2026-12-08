import { FindConfigOptionsDto } from '../../common/dtos/find.config.options.dto';
import { OwnershipScope } from '../../common/libraries/ownership.scope';
import { ItemCategoryEntity } from '../entities/item.category.entity';

export const itemCategoryFindConfig = (
    scope: OwnershipScope,
): FindConfigOptionsDto<ItemCategoryEntity> => ({
    searchableColumns: [],
    orderBy: 'created_at',
    orderDirection: 'DESC',
    columns: [],
    where: scope.where,
});
